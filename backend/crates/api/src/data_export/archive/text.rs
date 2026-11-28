//! Os dois textos do ZIP, no idioma da conta: o LEIA-ME (o que é o arquivo,
//! o que há em cada pasta e o que ficou de fora) e o `conta.txt` (a conta e
//! os logins). UTF-8 com BOM e linhas em CRLF, para o Bloco de Notas de
//! qualquer Windows mostrar os acentos e as quebras. Os textos seguem
//! `web/messages/CLAUDE.md`. Nada aqui é interpretado por quem abre: é texto
//! puro, e o que vem de usuário (nome, email) sai sem caracteres de controle.

use super::{
    csv,
    images::{Folder, Included, Limits},
    lang::{self, t},
    sheets::Doc,
};
use crate::{
    data_export::{file, types::DataExport},
    shared::Locale,
};

const BOM: &str = "\u{feff}";

/// Um texto em construção.
struct Text(String);

impl Text {
    fn new() -> Self {
        Self(String::from(BOM))
    }

    fn line(&mut self, line: impl AsRef<str>) {
        self.0.push_str(line.as_ref());
        self.0.push_str("\r\n");
    }

    fn blank(&mut self) {
        self.0.push_str("\r\n");
    }

    fn heading(&mut self, title: &str) {
        self.blank();
        self.line(title);
        self.blank();
    }

    /// `rótulo: valor`, com o valor numa linha só.
    fn field(&mut self, label: &str, value: &str) {
        self.line(format!("{label}: {}", one_line(value)));
    }

    fn finish(self) -> Vec<u8> {
        self.0.into_bytes()
    }
}

/// O texto de usuário numa linha: sem caracteres de controle, quebras de
/// linha do Unicode nem marcas que invertem a direção da leitura.
fn one_line(value: &str) -> String {
    value
        .chars()
        .map(|c| if csv::is_unprintable(c) { ' ' } else { c })
        .collect()
}

/// O LEIA-ME: o que é, quando foi gerado, o que há em cada arquivo e pasta
/// e o que ficou de fora.
pub fn readme(
    export: &DataExport,
    l: Locale,
    sheets: &[Doc],
    images: &Included,
    limits: Limits,
) -> Vec<u8> {
    let mut text = Text::new();
    text.line(t(
        l,
        "CÓPIA DOS SEUS DADOS NO TELEFRAG",
        "COPIA DE TUS DATOS EN TELEFRAG",
        "COPY OF YOUR TELEFRAG DATA",
    ));
    text.blank();
    text.line(file::about(l));
    text.line(format!(
        "{} {}.",
        t(l, "Gerada em", "Generada el", "Generated at"),
        lang::date(export.generated_at)
    ));

    text.heading(t(l, "O QUE HÁ AQUI", "QUÉ HAY AQUÍ", "WHAT IS HERE"));
    text.line(lang::account_file(l));
    text.line(t(
        l,
        "  A conta e os logins. Da senha, só a data em que foi criada.",
        "  La cuenta y los accesos. De la contraseña, solo la fecha en que se creó.",
        "  The account and its logins. For the password, only the date it was created.",
    ));
    if !sheets.is_empty() {
        text.blank();
        text.line(format!("{}/", lang::sheets_dir(l)));
        text.line(t(
            l,
            "  Uma planilha por assunto, em CSV, com as colunas separadas por ponto e vírgula. Abre no Excel, no LibreOffice e no Google Planilhas. Assunto sem registro não tem planilha. Entre parênteses, o número de linhas.",
            "  Una hoja por tema, en CSV, con las columnas separadas por punto y coma. Se abre en Excel, LibreOffice y Hojas de cálculo de Google. Un tema sin registros no tiene hoja. Entre paréntesis, el número de filas.",
            "  One spreadsheet per subject, in CSV, with columns separated by commas. It opens in Excel, LibreOffice, and Google Sheets. A subject with no records has no spreadsheet. In parentheses, the number of rows.",
        ));
        text.blank();
        for doc in sheets {
            let name = doc.entry.rsplit('/').next().unwrap_or(&doc.entry);
            text.line(format!("  {name} ({}): {}", doc.rows, doc.title));
        }
    }
    if images.total() > 0 {
        text.blank();
        text.line(format!("{}/", lang::images_dir(l)));
        text.line(t(
            l,
            "  As imagens que você enviou e que o site ainda guarda. Entre parênteses, quantas.",
            "  Las imágenes que enviaste y que el sitio todavía guarda. Entre paréntesis, cuántas.",
            "  The images you uploaded that the site still keeps. In parentheses, how many.",
        ));
        text.blank();
        for folder in Folder::ALL {
            let count = images.count(folder);
            if count > 0 {
                text.line(format!(
                    "  {}/ ({count}): {}",
                    folder.dir(l),
                    folder_about(folder, l)
                ));
            }
        }
    }
    text.blank();
    text.line(lang::json_file(l));
    text.line(t(
        l,
        "  Os mesmos dados num formato para programas, com os nomes dos campos em inglês.",
        "  Los mismos datos en un formato para programas, con los nombres de los campos en inglés.",
        "  The same data in a format for programs.",
    ));

    text.heading(t(
        l,
        "O QUE FICOU DE FORA",
        "QUÉ QUEDÓ FUERA",
        "WHAT WAS LEFT OUT",
    ));
    for line in left_out(l) {
        text.line(format!("- {line}"));
    }
    let megabytes = limits.total_bytes / (1024 * 1024);
    if images.left_out.over_the_limit > 0 {
        text.line(format!(
            "- {}: {}.",
            match l {
                Locale::Pt => format!(
                    "Imagens acima do limite da cópia ({megabytes} MB ou {} imagens)",
                    limits.images
                ),
                Locale::Es => format!(
                    "Imágenes por encima del límite de la copia ({megabytes} MB o {} imágenes)",
                    limits.images
                ),
                Locale::En => format!(
                    "Images over the limit of the copy ({megabytes} MB or {} images)",
                    limits.images
                ),
            },
            images.left_out.over_the_limit
        ));
    }
    if images.left_out.unreadable > 0 {
        text.line(format!(
            "- {}: {}. {}",
            t(
                l,
                "Imagens que o site não conseguiu ler",
                "Imágenes que el sitio no logró leer",
                "Images the site could not read",
            ),
            images.left_out.unreadable,
            t(
                l,
                "Nas planilhas, aparecem como não incluídas.",
                "En las hojas, aparecen como no incluidas.",
                "In the spreadsheets, they appear as not included.",
            )
        ));
    }
    if !sheets.is_empty() {
        text.blank();
        text.line(t(
            l,
            "Nas planilhas, o texto que começa com =, +, - ou @ leva um apóstrofo na frente, para não ser lido como fórmula.",
            "En las hojas, el texto que empieza con =, +, - o @ lleva un apóstrofo delante, para que no se lea como fórmula.",
            "In the spreadsheets, text that starts with =, +, -, or @ has an apostrophe in front, so it is not read as a formula.",
        ));
    }
    text.finish()
}

const fn folder_about(folder: Folder, l: Locale) -> &'static str {
    match folder {
        Folder::ProfilePhoto => t(
            l,
            "A foto de perfil.",
            "La foto de perfil.",
            "Your profile photo.",
        ),
        Folder::Communities => t(
            l,
            "Logos, capas e imagens de regras que você enviou.",
            "Logos, portadas e imágenes de reglas que enviaste.",
            "Logos, covers, and rules images you uploaded.",
        ),
        Folder::Screenshots => t(
            l,
            "Capturas de tela dos resultados. A planilha das capturas diz de qual partida é cada arquivo.",
            "Capturas de pantalla de los resultados. La hoja de las capturas dice de qué partida es cada archivo.",
            "Screenshots of results. The screenshots spreadsheet says which game each file is from.",
        ),
        Folder::Tickets => t(
            l,
            "Imagens que você anexou a chamados.",
            "Imágenes que adjuntaste a solicitudes.",
            "Images you attached to tickets.",
        ),
        Folder::Feedback => t(
            l,
            "Imagens que você anexou ao feedback.",
            "Imágenes que adjuntaste a los comentarios.",
            "Images you attached to feedback.",
        ),
    }
}

/// O que nunca entra na cópia.
const fn left_out(l: Locale) -> [&'static str; 5] {
    match l {
        Locale::Pt => [
            "A senha. O site guarda só um código que não permite recuperá-la.",
            "As chaves das notificações do navegador e os links das salas de veto, que dão acesso a elas.",
            "As imagens que já saíram do site.",
            "Logos, capas e imagens de regras enviados antes de o site registrar quem envia cada arquivo.",
            "De outras pessoas, só o necessário para entender o registro, como o apelido do adversário.",
        ],
        Locale::Es => [
            "La contraseña. El sitio guarda solo un código que no permite recuperarla.",
            "Las claves de las notificaciones del navegador y los enlaces de las salas de veto, que dan acceso a ellas.",
            "Las imágenes que ya salieron del sitio.",
            "Logos, portadas e imágenes de reglas enviados antes de que el sitio registrara quién envía cada archivo.",
            "De otras personas, solo lo necesario para entender el registro, como el apodo del rival.",
        ],
        Locale::En => [
            "The password. The site stores only a code that cannot be turned back into it.",
            "The keys of browser notifications and the links to veto rooms, which give access to them.",
            "Images that have already left the site.",
            "Logos, covers, and rules images uploaded before the site recorded who uploads each file.",
            "About other people, only what is needed to understand the record, such as the opponent’s nickname.",
        ],
    }
}

/// O `conta.txt`: a conta e os logins.
pub fn account(export: &DataExport, l: Locale) -> Vec<u8> {
    let account = &export.account;
    let mut text = Text::new();
    text.line(t(l, "CONTA", "CUENTA", "ACCOUNT"));
    text.blank();
    text.field(t(l, "Nome", "Nombre", "Name"), &account.display_name);
    match &account.email {
        Some(email) => text.field("Email", email),
        None => text.line(t(l, "Sem email.", "Sin email.", "No email.")),
    }
    text.field(
        t(l, "Idioma", "Idioma", "Language"),
        lang::language(&account.locale),
    );
    text.field(
        t(
            l,
            "Conta criada em",
            "Cuenta creada el",
            "Account created at",
        ),
        &lang::date(account.created_at),
    );
    match account.terms_accepted_at {
        Some(at) => text.field(
            t(
                l,
                "Termos de uso aceitos em",
                "Términos de uso aceptados el",
                "Terms of use accepted at",
            ),
            &lang::date(at),
        ),
        None => text.line(t(
            l,
            "Conta criada antes dos Termos de uso.",
            "Cuenta creada antes de los Términos de uso.",
            "Account created before the Terms of use.",
        )),
    }
    let photo = t(l, "Foto de perfil", "Foto de perfil", "Profile photo");
    match (&account.photo_file, &account.photo_url) {
        (Some(file), _) => text.field(photo, file),
        (None, Some(url)) => text.field(photo, url),
        (None, None) => text.line(t(
            l,
            "Sem foto enviada.",
            "Sin foto enviada.",
            "No photo uploaded.",
        )),
    }
    if let Some(url) = &account.discord_avatar_url {
        text.field(
            t(
                l,
                "Avatar do Discord",
                "Avatar de Discord",
                "Discord avatar",
            ),
            url,
        );
    }
    if let Some(at) = account.deletion_scheduled_for {
        text.field(
            t(
                l,
                "Exclusão da conta agendada para",
                "Eliminación de la cuenta programada para",
                "Account deletion scheduled for",
            ),
            &lang::date(at),
        );
    }
    if account.site_admin {
        text.line(t(
            l,
            "Esta conta administra o site.",
            "Esta cuenta administra el sitio.",
            "This account administers the site.",
        ));
    }

    text.heading(t(l, "LOGINS", "ACCESOS", "LOGINS"));
    let password = t(l, "Senha", "Contraseña", "Password");
    match export.sign_in.password_set_at {
        Some(at) => {
            text.field(
                password,
                &format!(
                    "{} {}",
                    t(l, "criada em", "creada el", "created at"),
                    lang::date(at)
                ),
            );
            text.line(t(
                l,
                "A senha em si não é guardada, só um código que não permite recuperá-la.",
                "La contraseña en sí no se guarda, solo un código que no permite recuperarla.",
                "The password itself is not stored, only a code that cannot be turned back into it.",
            ));
        }
        None => text.field(password, t(l, "não tem", "no tiene", "none")),
    }
    for provider in &export.sign_in.providers {
        text.field(
            lang::provider(&provider.provider),
            &format!(
                "{} {}, {} {}",
                t(l, "conta", "cuenta", "account"),
                provider.account_id,
                t(l, "vinculada em", "vinculada el", "linked at"),
                lang::date(provider.linked_at)
            ),
        );
    }
    text.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_text_stays_on_its_line() {
        assert_eq!(
            one_line("Ana\r\nEmail: outro@exemplo.com\u{1b}[2J"),
            "Ana  Email: outro@exemplo.com [2J"
        );
    }

    #[test]
    fn texts_have_bom_and_crlf() {
        let mut text = Text::new();
        text.line("a");
        text.heading("B");
        text.field("c", "d\ne");
        assert_eq!(
            String::from_utf8(text.finish()).unwrap(),
            "\u{feff}a\r\n\r\nB\r\n\r\nc: d e\r\n"
        );
    }
}
