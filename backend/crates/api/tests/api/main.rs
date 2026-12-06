//! Testes de rota da API, um módulo por domínio (os mesmos de `src/`). Ficam
//! num binário só: cada arquivo solto em `tests/` vira um binário que linka a
//! crate inteira de novo. O banco de cada teste vem de `db::test_db`.

mod admin;
mod audit;
mod auth;
mod common;
mod data_export;
mod db;
mod discord;
mod docs;
mod feedback;
mod health;
mod images;
mod invites;
mod lifecycle;
mod maps;
mod matches;
mod members;
mod my_tournaments;
mod notifications;
mod organizing;
mod origin;
mod participants;
mod ratings;
mod realtime;
mod scanners;
mod schema;
mod screenshots;
mod stages;
mod statistics;
mod team_page;
mod teams;
mod tenants;
mod tickets;
mod tournaments;
mod veto_rooms;
