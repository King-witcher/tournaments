-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).

-- Retenção legal, gravada por SQL pelo superadmin: até held_until, a rotina não apaga o rastro da pessoa.
create table legal_holds (
    id bigint generated always as identity not null,
    -- A pessoa (users.id), sem chave estrangeira: vale também para a conta excluída.
    user_id bigint not null,
    held_until timestamp with time zone not null,
    reason text not null,
    created_at timestamp with time zone default now() not null,
    constraint legal_holds_pkey PRIMARY KEY (id),
    -- Termina depois de criada.
    constraint legal_holds_held_until CHECK (held_until > created_at),
    -- O motivo (o pedido, a denúncia), de 1 a 2000 caracteres.
    constraint legal_holds_reason CHECK (char_length(reason) >= 1 AND char_length(reason) <= 2000)
);

CREATE INDEX legal_holds_user_idx ON legal_holds USING btree (user_id, held_until);
