-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

-- Quem enviou cada arquivo registrado, quando e de onde; sai 1 ano depois de o arquivo deixar de ser usado (released_at).
create table upload_records (
    id bigint generated always as identity not null,
    -- Quem enviou (users.id), sem chave estrangeira.
    user_id bigint not null,
    kind text not null,
    object_key text not null,
    content_type text not null,
    size integer not null,
    -- O IP do pedido que registrou o upload; nulo: sem IP (local, testes).
    ip inet,
    user_agent text,
    -- A comunidade (sem chave estrangeira); tenant_slug, o endereço de quando foi enviado. No feedback, a da página.
    tenant_id bigint,
    tenant_slug text,
    tournament_id bigint,
    tournament_slug text,
    created_at timestamp with time zone default now() not null,
    -- Quando o objeto entrou numa fila de exclusão do bucket; nulo: o arquivo ainda é usado.
    released_at timestamp with time zone,
    constraint upload_records_pkey PRIMARY KEY (id),
    constraint upload_records_object_key_key UNIQUE (object_key),
    -- Só WebP e JPEG, como os uploads.
    constraint upload_records_content_type CHECK (content_type = ANY (ARRAY['image/webp'::text, 'image/jpeg'::text])),
    -- O tipo de upload, de todo o site.
    constraint upload_records_kind CHECK (kind = ANY (ARRAY['avatar'::text, 'logo'::text, 'tenant_cover'::text, 'tournament_cover'::text, 'rules'::text, 'screenshot'::text, 'ticket'::text, 'feedback'::text])),
    -- A foto não tem comunidade; logo e capa da comunidade, sem torneio; o resto, menos o feedback, com torneio.
    constraint upload_records_scope CHECK (
    CASE kind
        WHEN 'avatar'::text THEN tenant_id IS NULL
        WHEN 'logo'::text THEN tenant_id IS NOT NULL AND tournament_id IS NULL
        WHEN 'tenant_cover'::text THEN tenant_id IS NOT NULL AND tournament_id IS NULL
        WHEN 'feedback'::text THEN true
        ELSE tournament_id IS NOT NULL
    END),
    -- O maior dos limites de upload (2 MB).
    constraint upload_records_size CHECK (size >= 1 AND size <= 2097152),
    -- A comunidade tem o endereço junto.
    constraint upload_records_tenant_labeled CHECK ((tenant_id IS NULL) = (tenant_slug IS NULL)),
    -- Torneio só com a comunidade.
    constraint upload_records_tournament_in_tenant CHECK (tournament_id IS NULL OR tenant_id IS NOT NULL),
    -- O torneio tem o endereço junto.
    constraint upload_records_tournament_labeled CHECK ((tournament_id IS NULL) = (tournament_slug IS NULL)),
    -- O navegador, cortado como o da sessão.
    constraint upload_records_user_agent CHECK (char_length(user_agent) >= 1 AND char_length(user_agent) <= 256)
);

CREATE INDEX upload_records_released_idx ON upload_records USING btree (released_at) WHERE (released_at IS NOT NULL);
CREATE INDEX upload_records_user_idx ON upload_records USING btree (user_id, created_at DESC);

-- O registro do upload só ganha released_at, uma vez.
CREATE TRIGGER upload_records_immutable BEFORE UPDATE ON upload_records FOR EACH ROW EXECUTE FUNCTION upload_records_immutable();

-- O registro do upload só ganha released_at, uma vez.
CREATE OR REPLACE FUNCTION upload_records_immutable()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if to_jsonb(new) - 'released_at' <> to_jsonb(old) - 'released_at'
       or (old.released_at is not null and new.released_at is distinct from old.released_at)
       or new.released_at is null
    then
        raise exception 'registro do upload % não muda', old.id
            using errcode = 'check_violation', constraint = 'upload_records_immutable';
    end if;
    return new;
end $function$;
