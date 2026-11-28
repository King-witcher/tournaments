//! Armazenamento de objetos pela API S3 genérica (AWS S3; R2 e MinIO pelo
//! `endpoint`). O `rusty-s3` só assina (SigV4 em URL assinada) e o HTTP é o
//! `reqwest`. O navegador manda e lê os objetos direto do bucket pelas URLs
//! assinadas que a API entrega; a API só confere (HEAD) e apaga. A exceção é
//! a cópia dos dados (`data_export`), que lê as imagens da própria pessoa
//! (`read`), uma por vez e com teto de tamanho.
//!
//! - **Envio** (`put_url`): PUT com `Content-Type` e `Content-Length`
//!   assinados. O navegador põe o `Content-Length` do arquivo sozinho, e
//!   assinatura que não confere é recusada pelo bucket: assim o tamanho fica
//!   limitado no próprio bucket também no R2, que não aceita o POST com
//!   policy. `If-None-Match: *`, também assinado, faz o bucket gravar só onde
//!   não há objeto: a URL serve uma vez, e o arquivo conferido depois não é
//!   trocado por outro do mesmo tamanho enquanto ela vale.
//! - **Leitura** (`get_url`): assinada no começo da hora e válida por duas,
//!   então a mesma página recarregada na mesma hora recebe a mesma URL (o
//!   navegador usa o cache) e toda URL entregue vale pelo menos uma hora.
//!
//! Há dois buckets com as mesmas chaves: o privado (screenshots), lido só por
//! URL assinada, e o público (logos e capas), que o CDN serve num endereço
//! fixo (`public_url`). No público, o envio grava também o `Cache-Control`
//! (`PUBLIC_CACHE`): o nome de cada objeto é aleatório e nunca muda de
//! conteúdo, então o CDN e o navegador guardam por um ano e nada precisa ser
//! invalidado. As imagens das regras guardam só uma hora (`RULES_CACHE`): saem
//! do bucket quando o texto deixa de usá-las, e o cache curto as tira do CDN
//! sem invalidação (que a API S3 genérica não tem).

use std::{
    sync::{Arc, OnceLock},
    time::Duration,
};

use anyhow::{Context, bail};
use chrono::{DateTime, Utc};
use reqwest::{StatusCode, Url, header};
use rusty_s3::{
    Bucket, Credentials, S3Action, UrlStyle,
    actions::{DeleteObjectsResponse, ObjectIdentifier},
};

/// De quanto em quanto tempo a URL de leitura muda (e o cache do navegador).
const READ_WINDOW_SECS: i64 = 60 * 60;
/// Validade da URL de leitura: a janela em que foi assinada e mais uma.
const READ_EXPIRES: Duration = Duration::from_secs(2 * READ_WINDOW_SECS as u64);
/// O que o navegador guarda de cada objeto (nunca muda: o nome é aleatório).
const READ_CACHE: &str = "private, max-age=3600, immutable";
/// Validade das requisições que a própria API faz (HEAD, DELETE).
const OWN_EXPIRES: Duration = Duration::from_secs(60);
/// Tempo máximo de uma ida ao bucket.
const TIMEOUT: Duration = Duration::from_secs(15);
/// Chaves por `DeleteObjects` (o limite do S3).
pub const DELETE_BATCH: usize = 1000;
/// O `Cache-Control` de cada objeto do bucket público, gravado no envio.
pub const PUBLIC_CACHE: &str = "public, max-age=31536000, immutable";
/// O `Cache-Control` das imagens das regras: o CDN para de servir a que saiu
/// do bucket em até uma hora.
pub const RULES_CACHE: &str = "public, max-age=3600";

/// Endereço do CDN do bucket público, definido uma vez na subida.
static PUBLIC_URL: OnceLock<String> = OnceLock::new();

/// Define o endereço do CDN do bucket público (`S3_PUBLIC_URL`), uma vez, na
/// subida; chamadas seguintes não mudam nada. É configuração do processo,
/// como o log: assim as respostas montam a URL de um logo ou de uma capa onde
/// quer que sejam montadas, sem levar o estado até lá.
pub fn set_public_url(base: &str) {
    let _ = PUBLIC_URL.set(base.trim_end_matches('/').to_owned());
}

/// A URL de `key` no CDN do bucket público; `None` sem o bucket público
/// configurado.
pub fn public_url(key: &str) -> Option<String> {
    PUBLIC_URL.get().map(|base| format!("{base}/{key}"))
}

/// O endereço do CDN do bucket público, sem barra no fim; `None` antes de
/// `set_public_url`.
pub fn public_base() -> Option<&'static str> {
    PUBLIC_URL.get().map(String::as_str)
}

/// As variáveis `S3_*`.
#[derive(Debug, Clone)]
pub struct StorageConfig {
    /// Endereço de um S3 compatível (R2, MinIO), com o bucket no caminho.
    /// Sem ele, a AWS da `region`, com o bucket no nome do host.
    pub endpoint: Option<String>,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

/// O bucket. Barato de clonar.
#[derive(Clone)]
pub struct Storage(Arc<Inner>);

struct Inner {
    bucket: Bucket,
    credentials: Credentials,
    http: reqwest::Client,
}

/// O que o HEAD diz de um objeto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectInfo {
    pub content_type: Option<String>,
    pub size: u64,
}

/// O que `read` encontrou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectRead {
    Found(Vec<u8>),
    /// Não existe (ou o bucket não deixa ler: ver `head`).
    Missing,
    /// Tem mais bytes que o teto pedido; nada foi guardado.
    TooLarge,
}

impl Storage {
    pub fn new(config: StorageConfig) -> anyhow::Result<Self> {
        let (endpoint, style) = match &config.endpoint {
            Some(url) => (url.parse().context("S3_ENDPOINT inválido")?, UrlStyle::Path),
            None => (
                format!("https://s3.{}.amazonaws.com", config.region)
                    .parse()
                    .context("S3_REGION inválida")?,
                UrlStyle::VirtualHost,
            ),
        };
        let bucket = Bucket::new(endpoint, style, config.bucket, config.region)
            .map_err(|e| anyhow::anyhow!("bucket inválido: {e:?}"))?;
        Ok(Self(Arc::new(Inner {
            bucket,
            credentials: Credentials::new(config.access_key_id, config.secret_access_key),
            http: reqwest::Client::builder()
                .user_agent("telefrag-api")
                .timeout(TIMEOUT)
                .build()
                .context("cliente HTTP")?,
        })))
    }

    /// URL para o navegador mandar `key` por PUT, válida por `expires` a
    /// partir de `now`. A requisição precisa levar `Content-Type:
    /// content_type`, `If-None-Match: *` e, com `cache_control`, o
    /// `Cache-Control` com esse valor (que o bucket grava no objeto), e ter
    /// exatamente `size` bytes; o bucket só grava se `key` ainda não existe.
    pub fn put_url(
        &self,
        key: &str,
        content_type: &str,
        size: u64,
        cache_control: Option<&str>,
        expires: Duration,
        now: DateTime<Utc>,
    ) -> Url {
        let inner = &self.0;
        let mut action = inner.bucket.put_object(Some(&inner.credentials), key);
        let headers = action.headers_mut();
        headers.insert("content-length", size.to_string());
        headers.insert("content-type", content_type.to_owned());
        headers.insert("if-none-match", "*");
        if let Some(value) = cache_control {
            headers.insert("cache-control", value.to_owned());
        }
        action.sign_with_time(expires, &timestamp(now))
    }

    /// URL de leitura de `key`, assinada no começo da hora de `now`.
    pub fn get_url(&self, key: &str, now: DateTime<Utc>) -> Url {
        let inner = &self.0;
        let mut action = inner.bucket.get_object(Some(&inner.credentials), key);
        action
            .query_mut()
            .insert("response-cache-control", READ_CACHE);
        action.sign_with_time(READ_EXPIRES, &from_second(read_window_start(now)))
    }

    /// Até quando vale a URL que `get_url` assina em `now`: entre uma e duas
    /// horas depois (a janela começa na hora cheia).
    pub fn get_url_valid_until(now: DateTime<Utc>) -> DateTime<Utc> {
        let start = DateTime::from_timestamp(read_window_start(now), 0).unwrap_or(now);
        start + READ_EXPIRES
    }

    /// O tipo e o tamanho de `key`; `None` se não existe. Sem a permissão
    /// `s3:ListBucket` (a política do README não dá), o S3 responde 403 em
    /// vez de 404 para o objeto que não existe: os dois contam como ausente.
    pub async fn head(&self, key: &str) -> anyhow::Result<Option<ObjectInfo>> {
        let inner = &self.0;
        let url = inner
            .bucket
            .head_object(Some(&inner.credentials), key)
            .sign(OWN_EXPIRES);
        let res = inner.http.head(url).send().await?;
        match res.status() {
            StatusCode::NOT_FOUND | StatusCode::FORBIDDEN => return Ok(None),
            s if !s.is_success() => bail!("HEAD no bucket respondeu {s}"),
            _ => {}
        }
        let headers = res.headers();
        let text = |name| headers.get(name).and_then(|v| v.to_str().ok());
        let size = text(header::CONTENT_LENGTH)
            .and_then(|v| v.parse().ok())
            .context("HEAD sem Content-Length")?;
        Ok(Some(ObjectInfo {
            content_type: text(header::CONTENT_TYPE).map(str::to_owned),
            size,
        }))
    }

    /// Lê `key` inteiro para a memória, até `max` bytes: o objeto maior é
    /// recusado pelo `Content-Length` ou, sem ele, assim que passa do teto,
    /// sem guardar o resto. A leitura toda cabe no `TIMEOUT`.
    pub async fn read(&self, key: &str, max: usize) -> anyhow::Result<ObjectRead> {
        let inner = &self.0;
        let url = inner
            .bucket
            .get_object(Some(&inner.credentials), key)
            .sign(OWN_EXPIRES);
        let mut res = inner.http.get(url).send().await?;
        match res.status() {
            StatusCode::NOT_FOUND | StatusCode::FORBIDDEN => return Ok(ObjectRead::Missing),
            s if !s.is_success() => bail!("GET no bucket respondeu {s}"),
            _ => {}
        }
        let announced = res.content_length().map(usize::try_from);
        if matches!(announced, Some(Err(_))) || matches!(announced, Some(Ok(len)) if len > max) {
            return Ok(ObjectRead::TooLarge);
        }
        let mut body = Vec::with_capacity(announced.and_then(Result::ok).unwrap_or(0));
        while let Some(chunk) = res.chunk().await? {
            if body.len() + chunk.len() > max {
                return Ok(ObjectRead::TooLarge);
            }
            body.extend_from_slice(&chunk);
        }
        Ok(ObjectRead::Found(body))
    }

    /// Apaga `keys` (até `DELETE_BATCH`) numa requisição só. Objeto que não
    /// existe conta como apagado. Devolve as chaves que o bucket não apagou.
    pub async fn delete(&self, keys: &[String]) -> anyhow::Result<Vec<String>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let inner = &self.0;
        let objects: Vec<ObjectIdentifier> = keys
            .iter()
            .map(|k| ObjectIdentifier::new(k.clone()))
            .collect();
        let mut action = inner
            .bucket
            .delete_objects(Some(&inner.credentials), objects.iter());
        action.set_quiet(true);
        // Numa URL assinada, a AWS recusa o `Content-MD5` fora da assinatura
        // (`HeadersNotSigned`). `body_with_md5` consome a ação, daí o clone.
        let (body, md5) = action.clone().body_with_md5();
        action.headers_mut().insert("content-md5", md5.clone());
        let url = action.sign(OWN_EXPIRES);
        let res = inner
            .http
            .post(url)
            .header("content-md5", md5)
            .body(body)
            .send()
            .await?;
        let status = res.status();
        let text = res.text().await?;
        if !status.is_success() {
            bail!("DeleteObjects no bucket respondeu {status}: {text}");
        }
        let parsed = DeleteObjectsResponse::parse(&text)
            .map_err(|e| anyhow::anyhow!("resposta do DeleteObjects: {e}"))?;
        Ok(parsed.errors.into_iter().map(|e| e.key).collect())
    }
}

fn timestamp(at: DateTime<Utc>) -> jiff::Timestamp {
    from_second(at.timestamp())
}

/// O começo da janela de leitura de `now`, em segundos: a hora cheia.
fn read_window_start(now: DateTime<Utc>) -> i64 {
    now.timestamp() - now.timestamp().rem_euclid(READ_WINDOW_SECS)
}

fn from_second(second: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(second).unwrap_or(jiff::Timestamp::UNIX_EPOCH)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn storage(endpoint: Option<&str>) -> Storage {
        Storage::new(StorageConfig {
            endpoint: endpoint.map(str::to_owned),
            region: "us-east-1".into(),
            bucket: "screenshots".into(),
            access_key_id: "AKIAIOSFODNN7EXAMPLE".into(),
            secret_access_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into(),
        })
        .unwrap()
    }

    fn at(rfc3339: &str) -> DateTime<Utc> {
        rfc3339.parse().unwrap()
    }

    fn query(url: &Url, name: &str) -> Option<String> {
        url.query_pairs()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.into_owned())
    }

    #[test]
    fn the_upload_signs_type_and_size() {
        let s = storage(None);
        let url = s.put_url(
            "screenshots/1/2/abc.webp",
            "image/webp",
            1234,
            None,
            Duration::from_secs(600),
            at("2026-10-28T12:34:56Z"),
        );
        assert_eq!(
            url.host_str(),
            Some("screenshots.s3.us-east-1.amazonaws.com")
        );
        assert_eq!(url.path(), "/screenshots/1/2/abc.webp");
        assert_eq!(
            query(&url, "X-Amz-SignedHeaders").as_deref(),
            Some("content-length;content-type;host;if-none-match")
        );
        assert_eq!(query(&url, "X-Amz-Expires").as_deref(), Some("600"));
        assert_eq!(
            query(&url, "X-Amz-Date").as_deref(),
            Some("20261028T123456Z")
        );
        // Outro tamanho é outra assinatura: o bucket recusa o envio que não
        // bate com o pedido.
        let other = s.put_url(
            "screenshots/1/2/abc.webp",
            "image/webp",
            1235,
            None,
            Duration::from_secs(600),
            at("2026-10-28T12:34:56Z"),
        );
        assert_ne!(
            query(&url, "X-Amz-Signature"),
            query(&other, "X-Amz-Signature")
        );
    }

    #[test]
    fn the_public_upload_signs_the_cache() {
        let url = storage(None).put_url(
            "logos/quake-br/abc.webp",
            "image/webp",
            1234,
            Some(PUBLIC_CACHE),
            Duration::from_secs(600),
            at("2026-10-28T12:34:56Z"),
        );
        assert_eq!(
            query(&url, "X-Amz-SignedHeaders").as_deref(),
            Some("cache-control;content-length;content-type;host;if-none-match")
        );
    }

    #[test]
    fn the_read_url_holds_for_the_hour() {
        let s = storage(Some("http://127.0.0.1:9000"));
        let key = "screenshots/1/2/abc.webp";
        let first = s.get_url(key, at("2026-10-28T12:00:01Z"));
        let later = s.get_url(key, at("2026-10-28T12:59:59Z"));
        let next = s.get_url(key, at("2026-10-28T13:00:00Z"));
        assert_eq!(first, later);
        assert_ne!(first, next);
        assert_eq!(
            first.as_str().split('?').next(),
            Some("http://127.0.0.1:9000/screenshots/screenshots/1/2/abc.webp")
        );
        assert_eq!(
            query(&first, "X-Amz-Date").as_deref(),
            Some("20261028T120000Z")
        );
        assert_eq!(query(&first, "X-Amz-Expires").as_deref(), Some("7200"));
        assert_eq!(
            query(&first, "response-cache-control").as_deref(),
            Some(READ_CACHE)
        );
    }
}
