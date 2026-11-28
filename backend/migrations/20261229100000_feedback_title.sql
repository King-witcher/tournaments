-- Feedback com título (28/11): o formulário pede um título curto, que a
-- lista da administração mostra no lugar do começo do texto, e a mensagem
-- passa a ser opcional. O tratamento ganha o estado "resolvido", entre o
-- visto e o arquivado.
--
-- Dados existentes: o título é a primeira linha da mensagem, sem espaços e
-- tabulações nas pontas, cortada em 120 caracteres (cortada, termina em "…"
-- dentro dos 120). A mensagem já começa sem espaço (a API a limpa), então a
-- primeira linha nunca é vazia; o 'Feedback' só garante o not null.

alter table feedback add column title text;

update feedback
set title = coalesce(nullif(case
        when length(first_line) > 120 then rtrim(left(first_line, 119), E' \t') || '…'
        else first_line
    end, ''), 'Feedback')
from (select id as line_id, btrim(split_part(message, E'\n', 1), E' \t') as first_line
      from feedback) as lines
where feedback.id = lines.line_id;

alter table feedback alter column title set not null;

alter table feedback add constraint feedback_title_check
    check (length(title) between 1 and 120 and title = btrim(title));

comment on column feedback.title is
    'O título, até o MAX_TITLE da API; sem espaços nas pontas.';
comment on constraint feedback_title_check on feedback is
    'O título tem de 1 a 120 caracteres, sem espaços nas pontas.';

-- A mensagem passa a ser opcional.
alter table feedback alter column message drop not null;
alter table feedback drop constraint feedback_message_check;
alter table feedback add constraint feedback_message_check
    check (message is null
           or (length(message) between 1 and 5000 and message = btrim(message)));

comment on column feedback.message is
    'O texto, até o MAX_MESSAGE da API; sem espaços nas pontas. Nulo: só o título.';
comment on constraint feedback_message_check on feedback is
    'A mensagem, quando há, tem de 1 a 5000 caracteres, sem espaços nas pontas.';

-- O estado resolvido.
alter table feedback drop constraint feedback_status_check;
alter table feedback add constraint feedback_status_check
    check (status in ('new', 'seen', 'resolved', 'archived'));

comment on constraint feedback_status_check on feedback is
    'O estado do tratamento: novo, visto, resolvido ou arquivado.';
