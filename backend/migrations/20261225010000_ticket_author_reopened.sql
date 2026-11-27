-- Chamados (docs/decisions/tickets.md): quando quem abriu reabre o chamado, ele
-- volta a esperar quem assumiu ("Esperando você"), como depois de uma
-- mensagem de quem abriu. A coluna guarda quando foi a última reabertura por
-- quem abriu; o chamado espera quem assumiu se ela é mais nova que a última
-- mensagem. Dados existentes: tabela de 20261225000000_tickets.sql, ainda sem
-- reabertura marcada; a coluna nasce nula.

alter table tickets add column author_reopened_at timestamptz;
comment on column tickets.author_reopened_at is
    'Quando quem abriu reabriu o chamado pela última vez; nulo se nunca reabriu.';

-- O guard, igual ao de 20261225000000_tickets.sql com a coluna nova entre as
-- que mudam.
create or replace function tickets_guard() returns trigger
language plpgsql as $$
declare
    mutable text[] := array['status', 'assignee_id', 'assigned_at', 'closed_by', 'closed_at',
                            'author_id', 'author_reopened_at'];
begin
    if tg_op = 'UPDATE' and (
        to_jsonb(new) - mutable <> to_jsonb(old) - mutable
        or (new.author_id is distinct from old.author_id and new.author_id is not null))
    then
        raise exception 'chamado % só muda de estado e de quem assumiu', old.id
            using errcode = 'check_violation', constraint = 'tickets_immutable';
    end if;
    if new.assignee_id is not null
       and new.assignee_id is distinct from (case when tg_op = 'UPDATE' then old.assignee_id end)
       and not exists (select 1 from tenant_members
                       where tenant_id = new.tenant_id and user_id = new.assignee_id
                         and left_at is null and role in ('organizer', 'owner'))
    then
        raise exception 'quem assume o chamado % não é da organização', new.number
            using errcode = 'check_violation', constraint = 'tickets_assignee_staff';
    end if;
    return new;
end $$;
