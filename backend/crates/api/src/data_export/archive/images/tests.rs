//! O plano das imagens: o que entra, com que nome, os tetos e o registro que
//! não serve.

use super::*;
use crate::data_export::db::{AccountRow, FeedbackRow, ScreenshotRow, TicketMessageRow, UploadRow};

const NO_LIMITS: Limits = Limits {
    total_bytes: u64::MAX,
    images: usize::MAX,
};

fn at() -> DateTime<Utc> {
    "2026-11-28T14:03:22Z".parse().unwrap()
}

/// Uma conta sem nada.
fn nothing() -> Collected {
    Collected {
        account: AccountRow {
            display_name: "Ana".into(),
            locale: "pt".into(),
            email: None,
            created_at: at(),
            terms_accepted_at: None,
            avatar_key: None,
            avatar_url: None,
            deletion_due_at: None,
            is_superadmin: false,
            password_set_at: None,
        },
        providers: vec![],
        account_activity: vec![],
        other_actions: vec![],
        communities: vec![],
        rating_history: vec![],
        tournaments: vec![],
        matches: vec![],
        games: vec![],
        match_history: vec![],
        veto_choices: vec![],
        screenshots: vec![],
        tickets: vec![],
        ticket_messages: vec![],
        feedback: vec![],
        uploads: vec![],
        notifications: vec![],
        push_subscriptions: vec![],
        veto_rooms: vec![],
    }
}

fn upload(kind: &str, key: &str, tournament: Option<&str>, released: bool) -> UploadRow {
    UploadRow {
        kind: kind.into(),
        object_key: key.into(),
        size: 1000,
        content_type: "image/webp".into(),
        community: (kind != "avatar").then(|| "quake-br".into()),
        tournament: tournament.map(Into::into),
        ip: None,
        browser: None,
        at: at(),
        released_at: released.then(at),
    }
}

fn screenshot(key: &str, size: i32) -> ScreenshotRow {
    ScreenshotRow {
        community: "Quake BR".into(),
        tournament: "Copa".into(),
        community_slug: "quake-br".into(),
        tournament_slug: "copa".into(),
        stage: 1,
        match_key: "wb-1-1".into(),
        game: 2,
        uploaded_at: at(),
        object_key: key.into(),
        content_type: "image/jpeg".into(),
        size,
    }
}

fn entries(plan: &Plan) -> Vec<&str> {
    plan.images.iter().map(|i| i.entry.as_str()).collect()
}

#[test]
fn what_the_person_sent_and_still_exists_gets_a_name_in_her_language() {
    let mut data = nothing();
    data.account.avatar_key = Some("avatars/a.webp".into());
    data.uploads = vec![
        upload("avatar", "avatars/a.webp", None, false),
        upload("logo", "logos/quake-br/antigo.webp", None, true),
        upload("logo", "logos/quake-br/l.webp", None, false),
        upload(
            "tournament_cover",
            "covers/quake-br/copa/c.webp",
            Some("copa"),
            false,
        ),
        upload("rules", "rules/quake-br/r.webp", Some("copa"), false),
        // Entra pela tabela das capturas, não por aqui.
        upload(
            "screenshot",
            "screenshots/quake-br/copa/wb-1-1/s.jpg",
            Some("copa"),
            false,
        ),
    ];
    data.screenshots = vec![screenshot("screenshots/quake-br/copa/wb-1-1/s.jpg", 1000)];
    data.ticket_messages = vec![TicketMessageRow {
        community: "Quake BR".into(),
        tournament: "Copa".into(),
        community_slug: "quake-br".into(),
        tournament_slug: "copa".into(),
        ticket: 3,
        at: at(),
        text: "oi".into(),
        image_keys: vec![
            "tickets/quake-br/copa/t1.webp".into(),
            "tickets/quake-br/copa/t2.jpg".into(),
        ],
        image_types: vec!["image/webp".into(), "image/jpeg".into()],
        image_sizes: vec![10, 20],
    }];
    data.feedback = vec![FeedbackRow {
        at: at(),
        title: "oi".into(),
        message: Some("oi".into()),
        page: "/".into(),
        locale: "pt".into(),
        browser: "x".into(),
        window_width: None,
        window_height: None,
        theme: "dark".into(),
        image_keys: vec!["feedback/f.webp".into()],
        image_types: vec!["image/webp".into()],
        image_sizes: vec![30],
    }];

    let pt = plan(&data, Locale::Pt, NO_LIMITS);
    assert_eq!(
        entries(&pt),
        [
            "imagens/foto-de-perfil/foto-de-perfil.webp",
            "imagens/comunidades/0001-logo-quake-br.webp",
            "imagens/comunidades/0002-capa-quake-br-copa.webp",
            "imagens/comunidades/0003-regras-quake-br-copa.webp",
            "imagens/capturas-de-tela/0001-quake-br-copa-wb-1-1-partida-2.jpg",
            "imagens/chamados/0001-quake-br-copa-chamado-3.webp",
            "imagens/chamados/0002-quake-br-copa-chamado-3.jpg",
            "imagens/feedback/0001-2026-11-28.webp",
        ]
    );
    assert_eq!((pt.over_the_limit, pt.unreadable), (0, 0));
    assert_eq!(pt.images[0].size, Some(1000));
    assert!(pt.images.iter().all(|i| names::is_safe(&i.entry)));

    let en = plan(&data, Locale::En, NO_LIMITS);
    assert_eq!(
        en.images[0].entry,
        "images/profile-photo/profile-photo.webp"
    );
    assert_eq!(
        en.images[4].entry,
        "images/screenshots/0001-quake-br-copa-wb-1-1-game-2.jpg"
    );
    let es = plan(&data, Locale::Es, NO_LIMITS);
    assert_eq!(
        es.images[2].entry,
        "imagenes/comunidades/0002-portada-quake-br-copa.webp"
    );
    assert_eq!(
        es.images[5].entry,
        "imagenes/solicitudes/0001-quake-br-copa-solicitud-3.webp"
    );
}

#[test]
fn past_a_limit_the_rest_stays_out() {
    let mut data = nothing();
    data.screenshots = (0..5)
        .map(|n| screenshot(&format!("screenshots/a/b/wb-1-1/{n}.jpg"), 400))
        .collect();
    let small = Limits {
        total_bytes: 1000,
        images: 100,
    };
    let by_bytes = plan(&data, Locale::Pt, small);
    assert_eq!((by_bytes.images.len(), by_bytes.over_the_limit), (2, 3));
    let few = Limits {
        total_bytes: u64::MAX,
        images: 4,
    };
    let by_count = plan(&data, Locale::Pt, few);
    assert_eq!((by_count.images.len(), by_count.over_the_limit), (4, 1));

    // Sem registro de upload, a foto conta pelo maior tamanho possível e o
    // tipo sai da extensão.
    data.account.avatar_key = Some("avatars/a.jpg".into());
    let photo = plan(&data, Locale::Pt, small);
    assert_eq!((photo.images.len(), photo.over_the_limit), (0, 6));
    let photo = plan(&data, Locale::Pt, NO_LIMITS);
    assert_eq!(
        photo.images[0].entry,
        "imagens/foto-de-perfil/foto-de-perfil.jpg"
    );
    assert_eq!(
        (photo.images[0].image_type, photo.images[0].size),
        (ImageType::Jpeg, None)
    );
}

#[test]
fn a_record_that_does_not_fit_is_refused() {
    let mut data = nothing();
    data.screenshots = vec![
        screenshot("feedback/de-outro-lugar.jpg", 100),
        screenshot("screenshots/../../segredo.jpg", 100),
        screenshot("screenshots/a/b/wb-1-1/vazio.jpg", 0),
        screenshot("screenshots/a/b/wb-1-1/enorme.jpg", 2 * 1024 * 1024 + 1),
        screenshot("screenshots/a/b/wb-1-1/negativo.jpg", -1),
        ScreenshotRow {
            content_type: "image/svg+xml".into(),
            ..screenshot("screenshots/a/b/wb-1-1/outro-tipo.jpg", 100)
        },
        screenshot("screenshots/a/b/wb-1-1/certo.jpg", 100),
        // O mesmo objeto duas vezes entra uma.
        screenshot("screenshots/a/b/wb-1-1/certo.jpg", 100),
    ];
    let plan = plan(&data, Locale::Pt, NO_LIMITS);
    assert_eq!(plan.images.len(), 1, "{:?}", entries(&plan));
    assert_eq!((plan.over_the_limit, plan.unreadable), (0, 6));
}

#[test]
fn keys_must_sit_in_the_folder_of_their_kind() {
    assert!(key_fits(
        "screenshots/quake-br/copa/wb-1-1/mapa-1-AAAAAAAAAAAAAAAAAAAAAA.webp",
        "screenshots/"
    ));
    assert!(key_fits("avatars/AAAAAAAAAAAAAAAAAAAAAA.jpg", "avatars/"));
    for (key, prefix) in [
        ("avatars/AAAAAAAAAAAAAAAAAAAAAA.jpg", "screenshots/"),
        ("screenshots/../feedback/x.webp", "screenshots/"),
        ("screenshots//x.webp", "screenshots/"),
        ("screenshots/x.webp?versionId=1", "screenshots/"),
        ("screenshots/x y.webp", "screenshots/"),
        ("screenshots/%2e%2e/x.webp", "screenshots/"),
        ("screenshots/.oculto.webp", "screenshots/"),
        ("screenshots/", "screenshots/"),
        ("/screenshots/x.webp", "screenshots/"),
    ] {
        assert!(!key_fits(key, prefix), "{key}");
    }
}

/// O endereço da comunidade e do torneio é conferido pelo banco, mas o nome
/// no ZIP não depende disso.
#[test]
fn entry_names_never_carry_text_as_it_came() {
    let mut data = nothing();
    data.screenshots = vec![ScreenshotRow {
        community_slug: "..\\..\\Windows".into(),
        tournament_slug: "a/../../b\r\n:c".into(),
        match_key: "../x".into(),
        ..screenshot("screenshots/a/b/wb-1-1/s.jpg", 100)
    }];
    data.uploads = vec![UploadRow {
        community: Some("CON".into()),
        tournament: Some("x".repeat(400)),
        ..upload("tournament_cover", "covers/a/b/c.webp", None, false)
    }];
    let plan = plan(&data, Locale::Pt, NO_LIMITS);
    assert_eq!(
        entries(&plan),
        [
            format!("imagens/comunidades/0001-capa-con-{}.webp", "x".repeat(30)).as_str(),
            "imagens/capturas-de-tela/0001-windows-a-b-c-x-partida-2.jpg",
        ]
    );
    assert!(plan.images.iter().all(|i| names::is_safe(&i.entry)));
}

#[test]
fn included_knows_what_got_in() {
    let mut data = nothing();
    data.screenshots = vec![
        screenshot("screenshots/a/b/wb-1-1/1.jpg", 100),
        screenshot("screenshots/a/b/wb-1-1/2.jpg", 100),
    ];
    let mut images = plan(&data, Locale::Pt, NO_LIMITS).images.into_iter();
    let mut included = Included::new(ExportLeftOut::default());
    included.add(images.next().unwrap());
    assert_eq!(included.total(), 1);
    assert_eq!(included.count(Folder::Screenshots), 1);
    assert_eq!(included.count(Folder::Feedback), 0);
    let keys = [
        "screenshots/a/b/wb-1-1/1.jpg".to_owned(),
        "screenshots/a/b/wb-1-1/2.jpg".to_owned(),
    ];
    assert_eq!(
        included.entries(&keys),
        (
            vec!["imagens/capturas-de-tela/0001-quake-br-copa-wb-1-1-partida-2.jpg".to_owned()],
            1
        )
    );
}
