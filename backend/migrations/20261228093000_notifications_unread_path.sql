-- Os avisos não lidos pelo caminho: quando a situação que um aviso pedia deixa
-- de valer (o mapa confirmado pelo prazo, o veto que acabou), a API marca como
-- lidos os de todos que levam àquela página (`notifications::resolve`), sem
-- saber quem os recebeu. Parcial, como `notifications_unread`: as lidas não
-- entram.
create index notifications_unread_path on notifications ((notice ->> 'path'))
    where read_at is null;

comment on index notifications_unread_path is
    'Os avisos não lidos de uma página, para marcar os que deixaram de valer.';
