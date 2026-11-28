-- Aceite dos Termos de uso (docs/decisions/legal.md): a conta só nasce com o
-- aceite marcado (no cadastro com senha e na primeira entrada por um
-- provedor), e a hora fica aqui. As contas de antes ficam com nulo: os termos
-- não existiam, e ninguém pede o aceite a elas depois. Não há número de
-- versão: o texto de cada data está no histórico do repositório.

alter table users add column terms_accepted_at timestamptz;

comment on column users.terms_accepted_at is
    'Quando a pessoa aceitou os Termos de uso, ao criar a conta; nulo: conta de antes dos termos (28/11/2026).';
