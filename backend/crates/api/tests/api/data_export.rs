//! A cópia dos dados (`GET /me/export`): o ZIP abre e tem o que a conta
//! jogou, no idioma dela, sem a senha nem nada de outra conta; as planilhas
//! têm BOM e fórmula neutralizada; as imagens são só as que a pessoa enviou;
//! a que não confere com o registro fica fora e o LEIA-ME diz; os nomes das
//! entradas são seguros; o registro do pedido, os limites (5 por hora por
//! conta, duas cópias ao mesmo tempo, uma por conta), o pedido que vem de
//! outro site ou por HEAD e o login exigido.

use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
};

use api::{AppState, shared::Storage};
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use zip::CompressionMethod;

use crate::common::*;
use crate::matches::{copa, play, players, single, start};

/// A resposta de um pedido de cópia.
struct Download {
    status: StatusCode,
    content_type: Option<String>,
    disposition: Option<String>,
    body: Vec<u8>,
}

impl Download {
    /// O corpo de um erro.
    fn error(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }

    /// O ZIP aberto: confere o 200 e o tipo.
    fn zip(&self) -> Zip {
        assert_eq!(
            self.status,
            StatusCode::OK,
            "{}",
            String::from_utf8_lossy(&self.body)
        );
        assert_eq!(self.content_type.as_deref(), Some("application/zip"));
        Zip::open(&self.body)
    }
}

/// As entradas de um ZIP, pelo nome.
struct Zip(BTreeMap<String, (CompressionMethod, Vec<u8>)>);

impl Zip {
    fn open(bytes: &[u8]) -> Self {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("não é um ZIP");
        let mut entries = BTreeMap::new();
        for i in 0..archive.len() {
            let mut file = archive.by_index(i).unwrap();
            let mut content = Vec::new();
            file.read_to_end(&mut content).unwrap();
            let name = file.name().unwrap().into_owned();
            assert!(
                entries
                    .insert(name.clone(), (file.compression(), content))
                    .is_none(),
                "entrada repetida: {name}"
            );
        }
        Self(entries)
    }

    fn names(&self) -> Vec<&str> {
        self.0.keys().map(String::as_str).collect()
    }

    fn bytes(&self, name: &str) -> &[u8] {
        let (_, content) = self
            .0
            .get(name)
            .unwrap_or_else(|| panic!("sem {name}: {:?}", self.names()));
        content
    }

    /// Um texto do ZIP, sem o BOM (que todos têm, menos o JSON).
    fn text(&self, name: &str) -> &str {
        let text = std::str::from_utf8(self.bytes(name)).unwrap();
        if name.ends_with(".json") {
            return text;
        }
        text.strip_prefix('\u{feff}')
            .unwrap_or_else(|| panic!("{name} sem BOM"))
    }

    fn json(&self, name: &str) -> Value {
        serde_json::from_str(self.text(name)).unwrap()
    }

    /// As imagens: as entradas da pasta `dir`.
    fn images(&self, dir: &str) -> Vec<(&str, &[u8])> {
        self.0
            .iter()
            .filter(|(name, _)| name.starts_with(dir))
            .map(|(name, (method, content))| {
                assert_eq!(*method, CompressionMethod::Stored, "{name}");
                (name.as_str(), content.as_slice())
            })
            .collect()
    }

    /// Todo o conteúdo, para procurar o que não pode estar em lugar nenhum.
    fn everything(&self) -> String {
        self.0
            .iter()
            .map(|(name, (_, content))| format!("{name}\n{}\n", String::from_utf8_lossy(content)))
            .collect()
    }

    /// Nenhum nome de entrada leva quem extrai para fora da pasta nem tem
    /// algo além de letras ASCII, dígitos, `.`, `_`, `-` e `/`.
    fn assert_safe_names(&self) {
        for name in self.names() {
            let safe = !name.is_empty()
                && name.len() <= 150
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
                && name
                    .split('/')
                    .all(|part| part.starts_with(|c: char| c.is_ascii_alphanumeric()))
                && !name.contains("..");
            assert!(safe, "nome de entrada inseguro: {name:?}");
        }
    }
}

/// O pedido de `who`.
async fn export(app: &Router, who: Option<&User>) -> Download {
    send(app, Request::get("/me/export"), who).await
}

/// Um pedido qualquer de `who` à rota (outro método, outros cabeçalhos).
async fn send(app: &Router, mut req: axum::http::request::Builder, who: Option<&User>) -> Download {
    if let Some(u) = who {
        req = req.header(header::COOKIE, &u.cookie);
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let header = |name| {
        res.headers()
            .get(name)
            .map(|v| v.to_str().unwrap().to_owned())
    };
    Download {
        status: res.status(),
        content_type: header(header::CONTENT_TYPE),
        disposition: header(header::CONTENT_DISPOSITION),
        body: res.into_body().collect().await.unwrap().to_bytes().to_vec(),
    }
}

/// Senha e email gravados direto, como o cadastro deixaria.
async fn with_password(db: &PgPool, who: &User, email: &str) {
    sqlx::query!("update users set email = $2 where id = $1", who.id, email)
        .execute(db)
        .await
        .unwrap();
    sqlx::query!(
        "insert into password_credentials (user_id, password_hash) values ($1, '$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA')",
        who.id
    )
    .execute(db)
    .await
    .unwrap();
}

async fn set_locale(db: &PgPool, who: &User, locale: &str) {
    sqlx::query!("update users set locale = $2 where id = $1", who.id, locale)
        .execute(db)
        .await
        .unwrap();
}

async fn set_nickname(db: &PgPool, who: &User, nickname: &str) {
    sqlx::query!(
        "update tenant_members set nickname = $2 where user_id = $1",
        who.id,
        nickname
    )
    .execute(db)
    .await
    .unwrap();
}

/// Um WebP de mentira com `size` bytes: o começo de um de verdade e `fill`
/// no resto, para saber de quem é.
fn webp(size: usize, fill: u8) -> Vec<u8> {
    let mut body = b"RIFF\0\0\0\0WEBPVP8 ".to_vec();
    body.resize(size, fill);
    body
}

fn jpeg(size: usize, fill: u8) -> Vec<u8> {
    let mut body = vec![0xFF, 0xD8, 0xFF, 0xE0];
    body.resize(size, fill);
    body
}

const TODAY: &str = "%Y-%m-%d";

#[tokio::test]
async fn the_zip_has_what_the_account_played_and_nothing_of_others() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 2).await;
    start(&app, &ana, copa(single(1, 1)), &[&p[0], &p[1]]).await;
    play(&app, &p[0], &p[1], "wb-1-1", 1, 0).await;
    with_password(&db, &p[0], "p1@exemplo.com").await;
    with_password(&db, &p[1], "p2@exemplo.com").await;
    sqlx::query!(
        "insert into push_subscriptions (user_id, endpoint, p256dh, auth, locale)
         values ($1, 'https://push.exemplo.com/de-p2', repeat('a', 87), repeat('b', 22), 'pt')",
        p[1].id
    )
    .execute(&db)
    .await
    .unwrap();

    let download = export(&app, Some(&p[0])).await;
    let today = chrono::Utc::now().format(TODAY);
    assert_eq!(
        download.disposition.as_deref(),
        Some(format!("attachment; filename=\"telefrag-meus-dados-{today}.zip\"").as_str())
    );
    let zip = download.zip();
    zip.assert_safe_names();
    // Só os assuntos com registro viram planilha; sem imagem, não há pasta.
    assert_eq!(
        zip.names(),
        [
            "LEIA-ME.txt",
            "conta.txt",
            "dados.json",
            "planilhas/atividade-da-conta.csv",
            "planilhas/comunidades.csv",
            "planilhas/historico-das-series.csv",
            "planilhas/outras-acoes.csv",
            "planilhas/partidas.csv",
            "planilhas/series.csv",
            "planilhas/sessoes.csv",
            "planilhas/torneios.csv",
        ]
    );
    // Sem o hash da senha nem nada da outra conta, em arquivo nenhum.
    let everything = zip.everything();
    for absent in ["argon2", "p2@exemplo.com", "de-p2", "X-Amz-Signature"] {
        assert!(!everything.contains(absent), "{absent}");
    }

    let account = zip.text("conta.txt");
    for line in [
        "Nome: P1\r\n",
        "Email: p1@exemplo.com\r\n",
        "Idioma: Português\r\n",
        "Senha: criada em 20",
        "Sem foto enviada.\r\n",
    ] {
        assert!(account.contains(line), "{line:?} em {account}");
    }

    let readme = zip.text("LEIA-ME.txt");
    for line in [
        "CÓPIA DOS SEUS DADOS NO TELEFRAG\r\n",
        "As datas estão em UTC.",
        "  partidas.csv (1): Partidas que você jogou.\r\n",
        "  sessoes.csv (1): Sessões abertas.\r\n",
        "separadas por ponto e vírgula",
        "- A senha. O site guarda só um código que não permite recuperá-la.\r\n",
    ] {
        assert!(readme.contains(line), "{line:?} em {readme}");
    }
    assert!(!readme.contains("imagens/") && !readme.contains("Imagens que não"));

    let games = zip.text("planilhas/partidas.csv");
    let mut lines = games.split("\r\n");
    assert_eq!(
        lines.next().unwrap(),
        "Comunidade;Torneio;Fase;Série;Partida;Mapa;Situação;Seus frags;Frags do adversário;\
         Resultado;Enviada em (UTC);Enviada por você;Contestada por você;\
         Comentário da sua contestação"
    );
    let row: Vec<&str> = lines.next().unwrap().split(';').collect();
    assert_eq!(
        row[..10],
        [
            "Tenant quake-br",
            "Copa de Outubro",
            "1",
            "wb-1-1",
            "1",
            "Awoken",
            "Confirmada",
            "10",
            "5",
            "Vitória"
        ]
    );
    assert_eq!(row[11..], ["Sim", "Não", ""]);
    assert_eq!(lines.collect::<Vec<_>>(), [""]);
    let matches = zip.text("planilhas/series.csv");
    assert!(
        matches.contains(
            "\r\nTenant quake-br;Copa de Outubro;1;wb-1-1;1;P2;Confirmada;1;0;Vitória\r\n"
        ),
        "{matches}"
    );

    // O mesmo no JSON, para programas.
    let file = zip.json("dados.json");
    assert!(zip.text("dados.json").starts_with("{\n  \"about\""));
    assert_eq!(file["account"]["display_name"], "P1");
    assert_eq!(file["account"]["email"], "p1@exemplo.com");
    assert!(file["sign_in"]["password_set_at"].is_string());
    assert_eq!(file["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(file["sessions"][0]["current"], true);
    assert_eq!(file["communities"][0]["name"], "Tenant quake-br");
    assert_eq!(file["communities"][0]["nickname"], "P1");
    assert_eq!(file["communities"][0]["url"], format!("{WEB}/quake-br"));
    assert_eq!(file["tournaments"][0]["tournament"], "Copa de Outubro");
    assert_eq!(
        file["tournaments"][0]["url"],
        format!("{WEB}/quake-br/copa")
    );
    assert_eq!(file["matches"][0]["match"], "wb-1-1");
    assert_eq!(file["matches"][0]["opponent"], "P2");
    assert_eq!(file["matches"][0]["won"], true);
    let games = file["games"].as_array().unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0]["your_frags"], 10);
    assert_eq!(games[0]["reported_by_you"], true);
    assert_eq!(file["push_subscriptions"], Value::Array(vec![]));
    assert_eq!(
        file["images_left_out"],
        json!({ "over_the_limit": 0, "unreadable": 0 })
    );

    // O próprio pedido vai ao registro e sai no arquivo, com o navegador e o IP
    // (aqui, sem nenhum dos dois).
    let actions: Vec<_> = file["account_activity"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["action"].as_str().unwrap())
        .collect();
    assert_eq!(actions, ["account.data_exported"]);
    assert!(
        zip.text("planilhas/atividade-da-conta.csv")
            .contains(";Cópia dos dados baixada;;;\r\n")
    );
    let (_, activity) = get(&app, "/me/activity", &p[0]).await;
    assert_eq!(activity["items"][0]["action"], "account.data_exported");
}

/// Nomes de arquivos e pastas, cabeçalhos, textos e o separador das planilhas
/// seguem o idioma da conta.
#[tokio::test]
async fn the_zip_speaks_the_language_of_the_account() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    let today = chrono::Utc::now().format(TODAY);

    set_locale(&db, &ana, "en").await;
    let download = export(&app, Some(&ana)).await;
    assert_eq!(
        download.disposition.as_deref(),
        Some(format!("attachment; filename=\"telefrag-my-data-{today}.zip\"").as_str())
    );
    let zip = download.zip();
    zip.assert_safe_names();
    assert_eq!(
        zip.names(),
        [
            "README.txt",
            "account.txt",
            "data.json",
            "spreadsheets/account-activity.csv",
            "spreadsheets/communities.csv",
            "spreadsheets/other-actions.csv",
            "spreadsheets/sessions.csv",
        ]
    );
    let communities = zip.text("spreadsheets/communities.csv");
    let start = format!(
        "Community,Address,Role,Nickname,Joined at (UTC),Left at (UTC),\
         Removed by the organizers,Rating,Games,Wins,Losses,Last game (UTC)\r\n\
         Tenant quake-br,{WEB}/quake-br,Owner,Ana,"
    );
    assert!(communities.starts_with(&start), "{communities}");
    assert!(
        zip.text("account.txt")
            .contains("Name: Ana\r\nNo email.\r\nLanguage: English\r\n")
    );
    let readme = zip.text("README.txt");
    assert!(readme.starts_with("COPY OF YOUR TELEFRAG DATA\r\n"));
    assert!(readme.contains("with columns separated by commas"));
    assert!(readme.contains("  communities.csv (1): Communities you are or were a member of"));
    assert_eq!(zip.json("data.json")["account"]["locale"], "en");

    set_locale(&db, &bia, "es").await;
    let download = export(&app, Some(&bia)).await;
    assert_eq!(
        download.disposition.as_deref(),
        Some(format!("attachment; filename=\"telefrag-mis-datos-{today}.zip\"").as_str())
    );
    let zip = download.zip();
    zip.assert_safe_names();
    assert_eq!(
        zip.names(),
        [
            "LEEME.txt",
            "cuenta.txt",
            "datos.json",
            "hojas-de-calculo/actividad-de-la-cuenta.csv",
            "hojas-de-calculo/comunidades.csv",
            "hojas-de-calculo/otras-acciones.csv",
            "hojas-de-calculo/sesiones.csv",
        ]
    );
    assert!(
        zip.text("hojas-de-calculo/comunidades.csv")
            .starts_with("Comunidad;Dirección;Rol;Apodo;"),
    );
    assert!(
        zip.text("LEEME.txt")
            .starts_with("COPIA DE TUS DATOS EN TELEFRAG\r\n")
    );
}

/// O apelido que é uma fórmula (o da própria pessoa e o do adversário, que
/// ela não escolheu) chega à planilha com o apóstrofo e num campo só.
#[tokio::test]
async fn formulas_in_the_sheets_are_neutralized() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, _) = quake_br(&db).await;
    let p = players(&app, &db, &ana, 2).await;
    start(&app, &ana, copa(single(1, 1)), &[&p[0], &p[1]]).await;
    play(&app, &p[0], &p[1], "wb-1-1", 1, 0).await;
    set_nickname(&db, &p[0], "@SUM(1+1)").await;
    set_nickname(&db, &p[1], "=HYPERLINK(\"http://x\";\"y\")").await;

    let zip = export(&app, Some(&p[0])).await.zip();
    let communities = zip.text("planilhas/comunidades.csv");
    assert!(
        communities.contains(";Jogador;'@SUM(1+1);"),
        "{communities}"
    );
    let matches = zip.text("planilhas/series.csv");
    assert!(
        matches.contains(";wb-1-1;1;\"'=HYPERLINK(\"\"http://x\"\";\"\"y\"\")\";Confirmada;"),
        "{matches}"
    );
    // Em planilha nenhuma uma célula começa por um caractere de fórmula.
    for name in zip.names().into_iter().filter(|n| n.ends_with(".csv")) {
        let text = zip.text(name);
        for start in ['=', '+', '@'] {
            for before in ["\r\n", ";", ";\""] {
                assert!(
                    !text.contains(&format!("{before}{start}")),
                    "{name}: {text}"
                );
            }
        }
        assert_eq!(zip.bytes(name)[..3], [0xEF, 0xBB, 0xBF], "{name}");
    }
    // O JSON é para programas: leva o dado como está.
    assert_eq!(
        zip.json("dados.json")["matches"][0]["opponent"],
        "=HYPERLINK(\"http://x\";\"y\")"
    );
}

/// Um app com os dois buckets no mesmo S3 falso, sobre o torneio de
/// `tickets::desk`.
async fn desk_with_buckets(db: &PgPool) -> (Router, crate::tickets::Desk) {
    let desk = crate::tickets::desk(db).await;
    let state = AppState {
        public_storage: Some(Storage::new(desk.s3.config()).unwrap()),
        ..desk.state.clone()
    };
    (app_from(state), desk)
}

/// Uma captura de tela anexada por SQL, com o registro que o envio deixaria.
async fn screenshot(db: &PgPool, who: &User, game: i16, key: &str, size: i32) {
    sqlx::query!(
        "insert into match_screenshots
             (tenant_id, tournament_id, stage, match_key, number, object_key, content_type,
              size, uploaded_by, attached_at, upload_expires_at)
         select t.tenant_id, t.id, 1, 'wb-1-1', $2, $3, 'image/webp', $4, $1, now(),
                now() + interval '10 minutes'
         from tournaments t where t.slug = 'copa'",
        who.id,
        game,
        key,
        size
    )
    .execute(db)
    .await
    .unwrap();
}

fn screenshot_key(game: i16) -> String {
    let random = "A".repeat(22);
    format!("screenshots/quake-br/copa/wb-1-1/mapa-{game}-{random}.webp")
}

/// Os objetos que `who` enviou e o site registrou, pelo nome no bucket.
async fn sent_by(db: &PgPool, who: &User) -> Vec<String> {
    sqlx::query_scalar!(
        "select object_key from upload_records where user_id = $1 order by id",
        who.id
    )
    .fetch_all(db)
    .await
    .unwrap()
}

/// Foto, logo, captura e anexos de chamado e de feedback da própria pessoa
/// vão no ZIP, sem compressão e com o nome que o servidor dá; os de outra
/// conta, não.
#[tokio::test]
async fn the_images_the_person_sent_go_in_and_nobody_elses() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, d) = desk_with_buckets(&db).await;
    let (p1, p2) = (&d.p1, &d.p2);

    // Pelo caminho de verdade: captura, chamado e feedback de cada um.
    for who in [p1, p2] {
        let (status, attached) =
            crate::screenshots::attach_screenshot(&app, who, "wb-1-1", 1).await;
        assert_eq!(status, StatusCode::OK, "{attached}");
        let image = crate::tickets::uploaded(&app, who).await;
        let ticket = json!({ "title": "Placar", "body": "Veja.", "images": [image] });
        let (status, opened) = crate::tickets::open_with(&app, who, ticket).await;
        assert_eq!(status, StatusCode::CREATED, "{opened}");
        let image = crate::feedback::uploaded(&app, who).await;
        crate::feedback::send(&app, who, json!({ "images": [image] })).await;
    }
    // A foto (sem registro de upload, como as de antes dele) e um logo.
    let photo = "avatars/AAAAAAAAAAAAAAAAAAAAAA.jpg";
    sqlx::query!(
        "update users set avatar_key = $2 where id = $1",
        p1.id,
        photo
    )
    .execute(&db)
    .await
    .unwrap();
    let logo = "logos/quake-br/BBBBBBBBBBBBBBBBBBBBBB.webp";
    sqlx::query(
        "insert into upload_records
             (user_id, kind, object_key, content_type, size, tenant_id, tenant_slug)
         select $1, 'logo', $2, 'image/webp', 700, id, slug from tenants",
    )
    .bind(p1.id)
    .bind(logo)
    .execute(&db)
    .await
    .unwrap();
    // No bucket, um conteúdo por pessoa: 1 nos de `p1`, 2 nos de `p2`.
    let mine = sent_by(&db, p1).await;
    let theirs = sent_by(&db, p2).await;
    assert_eq!((mine.len(), theirs.len()), (4, 3));
    for key in &mine {
        let size = if key == logo { 700 } else { 1000 };
        d.s3.put(key, "image/webp", webp(size, 1));
    }
    for key in &theirs {
        d.s3.put(key, "image/webp", webp(1000, 2));
    }
    d.s3.put(photo, "image/jpeg", jpeg(500, 1));

    let zip = export(&app, Some(p1)).await.zip();
    zip.assert_safe_names();
    let today = chrono::Utc::now().format(TODAY);
    let images = zip.images("imagens/");
    let names: Vec<&str> = images.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        names,
        [
            "imagens/capturas-de-tela/0001-quake-br-copa-wb-1-1-partida-1.webp",
            "imagens/chamados/0001-quake-br-copa-chamado-1.webp",
            "imagens/comunidades/0001-logo-quake-br.webp",
            format!("imagens/feedback/0001-{today}.webp").as_str(),
            "imagens/foto-de-perfil/foto-de-perfil.jpg",
        ]
    );
    assert_eq!(images[0].1, webp(1000, 1));
    assert_eq!(images[2].1, webp(700, 1));
    assert_eq!(images[4].1, jpeg(500, 1));
    // Nenhum byte de `p2` em entrada nenhuma.
    for (name, (_, content)) in &zip.0 {
        assert!(!content.windows(8).any(|w| w == [2; 8]), "{name}");
    }

    // Cada registro diz onde está a imagem dele.
    let screenshots = zip.text("planilhas/capturas-de-tela.csv");
    assert!(
        screenshots.contains(";wb-1-1;1;")
            && screenshots
                .trim_end()
                .ends_with(";imagens/capturas-de-tela/0001-quake-br-copa-wb-1-1-partida-1.webp"),
        "{screenshots}"
    );
    let messages = zip.text("planilhas/mensagens-de-chamados.csv");
    assert!(
        messages.contains(";Veja.;imagens/chamados/0001-quake-br-copa-chamado-1.webp;\r\n"),
        "{messages}"
    );
    let uploads = zip.text("planilhas/arquivos-enviados.csv");
    assert!(
        uploads.contains(";imagens/comunidades/0001-logo-quake-br.webp;;700;image/webp;quake-br;"),
        "{uploads}"
    );
    assert!(!uploads.contains("Não incluído"), "{uploads}");
    assert!(
        zip.text("conta.txt")
            .contains("Foto de perfil: imagens/foto-de-perfil/foto-de-perfil.jpg\r\n")
    );
    let readme = zip.text("LEIA-ME.txt");
    for line in [
        "imagens/\r\n",
        "  foto-de-perfil/ (1): A foto de perfil.\r\n",
        "  comunidades/ (1): ",
        "  capturas-de-tela/ (1): ",
        "  chamados/ (1): ",
        "  feedback/ (1): ",
    ] {
        assert!(readme.contains(line), "{line:?} em {readme}");
    }
    assert!(!readme.contains("Imagens que não"), "{readme}");
    let file = zip.json("dados.json");
    assert_eq!(
        file["screenshots"][0]["file"],
        "imagens/capturas-de-tela/0001-quake-br-copa-wb-1-1-partida-1.webp"
    );
    assert_eq!(
        file["feedback"][0]["images"],
        json!([format!("imagens/feedback/0001-{today}.webp")])
    );
    assert_eq!(
        file["account"]["photo_file"],
        "imagens/foto-de-perfil/foto-de-perfil.jpg"
    );
    // Sem link assinado: as imagens já estão no arquivo.
    assert!(!zip.everything().contains("X-Amz-"));

    // A outra conta leva as dela, e só.
    let zip = export(&app, Some(p2)).await.zip();
    let images = zip.images("imagens/");
    assert_eq!(images.len(), 3);
    for (name, content) in images {
        assert_eq!(content, webp(1000, 2), "{name}");
    }
}

/// O que não é o que o banco registrou fica fora: maior que o registrado
/// (o teto de cada imagem), menor, com outro conteúdo ou sumido do bucket.
/// O LEIA-ME conta, e a planilha marca.
#[tokio::test]
async fn an_image_that_is_not_what_was_recorded_stays_out_and_the_readme_says() {
    let (db, _lease) = crate::db::test_db().await;
    let cup = crate::screenshots::cup(&db, 5, json!({})).await;
    let keys: Vec<String> = (1..=5).map(screenshot_key).collect();
    for (key, game) in keys.iter().zip(1i16..) {
        screenshot(&db, &cup.p1, game, key, 100).await;
    }
    cup.s3.put(&keys[0], "image/webp", webp(100, 1));
    cup.s3.put(&keys[1], "image/webp", webp(5000, 1));
    cup.s3.put(&keys[2], "image/webp", webp(50, 1));
    let mut page = b"<html><script>alert(1)</script>".to_vec();
    page.resize(100, b' ');
    cup.s3.put(&keys[3], "image/webp", page);
    // A quinta não está no bucket.

    let zip = export(&cup.app, Some(&cup.p1)).await.zip();
    let images = zip.images("imagens/");
    assert_eq!(images.len(), 1, "{:?}", zip.names());
    assert_eq!(
        images[0],
        (
            "imagens/capturas-de-tela/0001-quake-br-copa-wb-1-1-partida-1.webp",
            webp(100, 1).as_slice()
        )
    );
    assert!(!zip.everything().contains("<script>"));
    let readme = zip.text("LEIA-ME.txt");
    assert!(
        readme.contains(
            "- Imagens que o site não conseguiu ler: 4. Nas planilhas, aparecem como não incluídas.\r\n"
        ),
        "{readme}"
    );
    assert!(readme.contains("  capturas-de-tela/ (1): "), "{readme}");
    let screenshots = zip.text("planilhas/capturas-de-tela.csv");
    assert_eq!(screenshots.matches(";Não incluída\r\n").count(), 4);
    let file = zip.json("dados.json");
    assert_eq!(
        file["images_left_out"],
        json!({ "over_the_limit": 0, "unreadable": 4 })
    );
    assert!(file["screenshots"][1]["file"].is_null());

    // Sem o bucket configurado, a cópia sai sem as imagens e diz quantas.
    let zip = export(&app(db.clone()), Some(&cup.p1)).await.zip();
    assert!(zip.images("imagens/").is_empty());
    assert!(
        zip.text("LEIA-ME.txt")
            .contains("- Imagens que o site não conseguiu ler: 5."),
    );
}

#[tokio::test]
async fn five_per_hour() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    for _ in 0..5 {
        export(&app, Some(&ana)).await.zip();
    }
    let download = export(&app, Some(&ana)).await;
    assert_eq!(download.status, StatusCode::TOO_MANY_REQUESTS);
    let body = download.error();
    assert_eq!(body["error"], "data_export.rate_limited");
    assert_eq!(body["params"]["minutes"], 60);

    // O limite é por conta.
    let bia = user(&db, "Bia").await;
    assert_eq!(export(&app, Some(&bia)).await.status, StatusCode::OK);
}

/// Duas cópias são montadas por vez no site inteiro; a terceira recebe 503,
/// que não gasta o limite da hora, e passa quando uma das duas acaba.
#[tokio::test]
async fn the_third_copy_at_once_is_refused() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    // Duas outras contas (ids que não existem) com a cópia em andamento.
    let first = state.data_exports.start(-1).unwrap();
    let _second = state.data_exports.start(-2).unwrap();
    for _ in 0..6 {
        let download = export(&app, Some(&ana)).await;
        assert_eq!(download.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(download.error(), err("data_export.busy"));
    }
    drop(first);
    // Cada cópia larga a vaga ao terminar: cinco seguidas cabem numa.
    for _ in 0..5 {
        export(&app, Some(&ana)).await.zip();
    }
    assert_eq!(
        export(&app, Some(&ana)).await.status,
        StatusCode::TOO_MANY_REQUESTS
    );
}

/// Uma cópia por conta de cada vez: a segunda recebe 409, sem gastar o
/// limite da hora, e a de outra conta passa.
#[tokio::test]
async fn one_copy_at_a_time_per_account() {
    let (db, _lease) = crate::db::test_db().await;
    let state = state(db.clone());
    let app = app_from(state.clone());
    let ana = user(&db, "Ana").await;
    let bia = user(&db, "Bia").await;
    let running = state.data_exports.start(ana.id).unwrap();
    for _ in 0..6 {
        let download = export(&app, Some(&ana)).await;
        assert_eq!(download.status, StatusCode::CONFLICT);
        assert_eq!(download.error(), err("data_export.in_progress"));
    }
    export(&app, Some(&bia)).await.zip();
    drop(running);
    export(&app, Some(&ana)).await.zip();
    // A vaga volta quando a cópia termina.
    assert!(state.data_exports.start(ana.id).is_ok());
}

/// O link numa página de outro site (a navegação leva o cookie) e o HEAD
/// não montam a cópia: nada vai ao registro e o limite da hora fica inteiro.
#[tokio::test]
async fn a_page_of_another_site_and_a_head_get_nothing() {
    let (db, _lease) = crate::db::test_db().await;
    let app = app(db.clone());
    let ana = user(&db, "Ana").await;
    for _ in 0..6 {
        let cross = Request::get("/me/export")
            .header("sec-fetch-site", "cross-site")
            .header("sec-fetch-mode", "navigate");
        let download = send(&app, cross, Some(&ana)).await;
        assert_eq!(download.status, StatusCode::FORBIDDEN);
        assert_eq!(download.error(), err("request.cross_origin"));
        let head = send(&app, Request::head("/me/export"), Some(&ana)).await;
        assert_eq!(head.status, StatusCode::METHOD_NOT_ALLOWED);
        assert!(head.body.is_empty());
    }
    let (_, activity) = get(&app, "/me/activity", &ana).await;
    assert_eq!(activity["items"], json!([]));
    // O front, que é do mesmo site, passa, e as 5 da hora estão lá.
    for _ in 0..5 {
        let same = Request::get("/me/export").header("sec-fetch-site", "same-site");
        send(&app, same, Some(&ana)).await.zip();
    }
}

#[tokio::test]
async fn needs_a_session() {
    let (db, _lease) = crate::db::test_db().await;
    let download = export(&app(db), None).await;
    assert_eq!(download.status, StatusCode::UNAUTHORIZED);
    assert_eq!(download.error(), err("auth.unauthenticated"));
}

/// Quem enviou cada arquivo, de onde (o rastro que fica depois da exclusão):
/// os da pessoa, com IP, navegador e a saída; os de outra conta, não.
#[tokio::test]
async fn the_copy_has_who_sent_each_upload_and_from_where() {
    let (db, _lease) = crate::db::test_db().await;
    let (app, ana, bia) = quake_br(&db).await;
    sqlx::query(
        "insert into upload_records
             (user_id, kind, object_key, content_type, size, ip, user_agent, tenant_id,
              tenant_slug, created_at, released_at)
         values ($1, 'logo', 'logos/quake-br/a.jpg', 'image/jpeg', 1000, '203.0.113.9',
                 'Navegador/2', 1, 'quake-br', now() - interval '2 days', now() - interval '1 day'),
                ($2, 'avatar', 'avatars/b.jpg', 'image/jpeg', 900, '198.51.100.1', null, null,
                 null, now(), null)",
    )
    .bind(ana.id)
    .bind(bia.id)
    .execute(&db)
    .await
    .unwrap();
    let zip = export(&app, Some(&ana)).await.zip();
    let file = zip.json("dados.json");
    let uploads = file["uploads"].as_array().unwrap();
    assert_eq!(uploads.len(), 1, "{uploads:?}");
    let logo = &uploads[0];
    assert_eq!(
        (
            &logo["kind"],
            &logo["file"],
            &logo["included_as"],
            &logo["size"],
            &logo["content_type"],
            &logo["community"],
            &logo["tournament"],
            &logo["ip"],
            &logo["browser"],
        ),
        (
            &json!("logo"),
            &json!("logos/quake-br/a.jpg"),
            &Value::Null,
            &json!(1000),
            &json!("image/jpeg"),
            &json!("quake-br"),
            &Value::Null,
            &json!("203.0.113.9"),
            &json!("Navegador/2"),
        )
    );
    assert!(
        logo["at"].is_string() && logo["released_at"].is_string(),
        "{logo}"
    );
    // O arquivo que já saiu do site não é procurado no bucket nem contado
    // como imagem que faltou.
    let sheet = zip.text("planilhas/arquivos-enviados.csv");
    let row = sheet.split("\r\n").nth(1).unwrap();
    assert!(row.starts_with("Logo da comunidade;20"), "{row}");
    assert!(
        row.ends_with(";1000;image/jpeg;quake-br;;203.0.113.9;Navegador/2;logos/quake-br/a.jpg"),
        "{row}"
    );
    assert!(!zip.text("LEIA-ME.txt").contains("Imagens que não"));
    assert!(!zip.everything().contains("198.51.100.1"));
}
