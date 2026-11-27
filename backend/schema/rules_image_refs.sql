-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table rules_image_refs (
    tenant_id bigint not null,
    tournament_id bigint not null,
    locale text,
    image_id bigint not null,
    constraint rules_image_refs_tenant_id_image_id_fkey FOREIGN KEY (tenant_id, image_id) REFERENCES rules_images(tenant_id, id),
    constraint rules_image_refs_tenant_id_tournament_id_fkey FOREIGN KEY (tenant_id, tournament_id) REFERENCES tournaments(tenant_id, id) ON DELETE CASCADE,
    constraint rules_image_refs_tournament_id_locale_fkey FOREIGN KEY (tournament_id, locale) REFERENCES tournament_translations(tournament_id, locale) ON DELETE CASCADE
);

CREATE INDEX rules_image_refs_image_idx ON rules_image_refs USING btree (image_id);
CREATE UNIQUE INDEX rules_image_refs_original ON rules_image_refs USING btree (tournament_id, image_id) WHERE (locale IS NULL);
CREATE UNIQUE INDEX rules_image_refs_translation ON rules_image_refs USING btree (tournament_id, locale, image_id) WHERE (locale IS NOT NULL);

CREATE TRIGGER rules_image_refs_deleted AFTER DELETE ON rules_image_refs FOR EACH ROW EXECUTE FUNCTION rules_image_refs_deleted();

CREATE OR REPLACE FUNCTION rules_image_refs_deleted()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    perform 1 from rules_images where id = old.image_id for update;
    if found and not exists (select 1 from rules_image_refs where image_id = old.image_id) then
        delete from rules_images where id = old.image_id;
    end if;
    return null;
end $function$;
