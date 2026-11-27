-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table tournament_translations (
    tournament_id bigint not null,
    locale text not null,
    name text not null,
    description text default ''::text not null,
    rules text default ''::text not null,
    constraint tournament_translations_pkey PRIMARY KEY (tournament_id, locale),
    constraint tournament_translations_tournament_id_fkey FOREIGN KEY (tournament_id) REFERENCES tournaments(id) ON DELETE CASCADE,
    constraint tournament_translations_description_check CHECK (length(description) <= 2000),
    constraint tournament_translations_locale_check CHECK (locale = ANY (ARRAY['pt'::text, 'es'::text, 'en'::text])),
    constraint tournament_translations_name_check CHECK (length(name) >= 1 AND length(name) <= 80),
    constraint tournament_translations_rules_check CHECK (length(rules) <= 20000)
);

CREATE TRIGGER tournament_translations_not_original BEFORE INSERT OR UPDATE ON tournament_translations FOR EACH ROW EXECUTE FUNCTION tournament_translations_not_original();

CREATE OR REPLACE FUNCTION tournament_translations_not_original()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if exists (select 1 from tournaments where id = new.tournament_id and locale = new.locale) then
        raise exception 'tradução no idioma original do torneio %', new.tournament_id
            using errcode = 'check_violation', constraint = 'tournament_translations_not_original';
    end if;
    return new;
end $function$;
