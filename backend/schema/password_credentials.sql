-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

create table password_credentials (
    user_id bigint not null,
    password_hash text not null,
    created_at timestamp with time zone default now() not null,
    constraint password_credentials_pkey PRIMARY KEY (user_id),
    constraint password_credentials_user_id_fkey FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
    constraint password_credentials_password_hash_format CHECK (password_hash ~~ '$argon2id$%'::text)
);

CREATE TRIGGER password_credentials_email_required BEFORE INSERT OR UPDATE OF user_id ON password_credentials FOR EACH ROW EXECUTE FUNCTION password_credentials_email_required();
CREATE TRIGGER password_credentials_user_deleted BEFORE INSERT OR UPDATE ON password_credentials FOR EACH ROW EXECUTE FUNCTION refuse_deleted_user('password_credentials_user_deleted');

CREATE OR REPLACE FUNCTION password_credentials_email_required()
 RETURNS trigger
 LANGUAGE plpgsql
AS $function$
begin
    if (select email from users where id = new.user_id for share) is null then
        raise exception 'usuário % sem email não pode ter senha', new.user_id
            using errcode = 'check_violation', constraint = 'password_credentials_email_required';
    end if;
    return new;
end $function$;
