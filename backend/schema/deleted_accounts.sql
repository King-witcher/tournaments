-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

-- Registro selado da conta excluída: quem ela era, por 1 ano (keep_until), só para a administração do site.
create table deleted_accounts (
    -- O id da conta (users.id), sem chave estrangeira.
    user_id bigint not null,
    email text,
    display_name text not null,
    -- A foto enviada, de antes da exclusão (o arquivo sai do bucket).
    avatar_key text,
    -- O avatar do Discord, de antes da exclusão.
    avatar_url text,
    -- [{provider, provider_user_id, linked_at}]: os logins pelo Discord e pelo Google.
    identities jsonb not null,
    had_password boolean not null,
    -- [{tenant_id, tenant_slug, tenant_name, nickname, role, joined_at, left_at}]: todas as comunidades, também as que já tinha deixado.
    nicknames jsonb not null,
    account_created_at timestamp with time zone not null,
    deleted_at timestamp with time zone default now() not null,
    keep_until timestamp with time zone not null,
    constraint deleted_accounts_pkey PRIMARY KEY (user_id),
    -- identities é uma lista.
    constraint deleted_accounts_identities CHECK (jsonb_typeof(identities) = 'array'::text),
    -- Guardado até depois da exclusão.
    constraint deleted_accounts_keep_until CHECK (keep_until > deleted_at),
    -- nicknames é uma lista.
    constraint deleted_accounts_nicknames CHECK (jsonb_typeof(nicknames) = 'array'::text)
);

-- O registro da conta excluída não muda.
CREATE TRIGGER deleted_accounts_immutable BEFORE UPDATE ON deleted_accounts FOR EACH ROW EXECUTE FUNCTION deleted_accounts_immutable();

-- O registro da conta excluída não muda.
CREATE OR REPLACE FUNCTION deleted_accounts_immutable()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    raise exception 'registro da conta excluída % não muda', old.user_id
        using errcode = 'check_violation', constraint = 'deleted_accounts_immutable';
end $function$;
