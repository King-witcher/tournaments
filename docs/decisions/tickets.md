# Chamados

Dentro de um torneio, quem joga fala com a organização: denúncia de jogador, problema que impede jogar, pedido de saída. No código, `tickets`; na interface, "Chamado" (es "Solicitud", en "Ticket"). Telas em `tournaments-ui.md` ("Chamados"). "Assumido" é decisão minha, fácil de mudar.

## O chamado

- **Sem tipos** (do usuário): para quem joga é só "chamado", com título (até 120), descrição e imagens. A descrição é a primeira mensagem da conversa.
- **Número por torneio** (do usuário): o identificador público é `#12`, sequencial em cada torneio (`ticket_numbers` trava a linha do torneio, então dois chamados ao mesmo tempo pegam números seguidos). Endereço `/{comunidade}/{torneio}/tickets/{n}`.
- **Estado aberto ou fechado**, com quem assumiu e quando, quem fechou e quando. Fechar não tira quem assumiu; reabrir volta com ele (assumido).
- **Série opcional** (do usuário): só quando aberto pelo "Relatar problema" da série, e só a organização a vê. Sem chave estrangeira (assumido): série não é linha de tabela (a chave é refeita do histórico) e a fase pode sair do torneio depois de desfazer o início. A API confere que a série existe ao abrir (`ticket.match_not_found`).
- **Conta excluída**: autor, quem assumiu, quem fechou e autor da mensagem continuam apontando para a participação na comunidade (`tenant_members`), que a anonimização não apaga: o chamado e as mensagens aparecem como "Conta excluída" (o apelido vazio). O `set null` das chaves (o padrão de `author_set_null_guards`) só vale se a linha da participação sair do banco, o que nenhuma rota faz; `by_author` guarda de que lado era a mensagem. Quem enviou cada imagem fica no rastro (`upload_records`, `deletion.md`, "Rastro depois da exclusão").
- **Excluir o torneio** apaga os chamados, e as imagens vão para a fila de exclusão. As imagens ficam enquanto o torneio existir, sem prazo depois do fim (assumido; os screenshots saem 30 dias depois).

## Quem vê e faz o quê

- **Abre**: qualquer membro que vê o torneio (assumido), também a organização. No rascunho, só a organização, como o torneio.
- **Vê**: só quem abriu e a organização ativa (organizer e owner) (do usuário). Qualquer outro, também o denunciado, recebe 404 `ticket.not_found` (não 403: nem a existência vaza).
- **Escreve**: os dois lados, com o chamado aberto (do usuário). Fechado, 409 `ticket.closed` (o banco também recusa).
- **Fecha e reabre**: quem abriu e a organização (fechar, do usuário; reabrir, assumido). Repetir é sem efeito (204). Quem abriu reabrir avisa quem assumiu (ou a organização, sem ninguém) e devolve o chamado a "Esperando você" de quem assumiu (`author_reopened_at`, assumido; pedido da revisão independente).
- **Assumir** (do usuário: evitar "race condition humana"): só a organização; `update ... where assignee_id is null` no banco, com o chamado travado. Quem chega depois recebe 409 `ticket.already_assigned` com `{name}`, o apelido de quem assumiu, e a tela recarrega mostrando-o. Quem já assumiu, assume de novo sem erro. Quem assumiu e saiu da organização (papel, saída) não segura mais: o chamado conta como sem ninguém (assumido). **Liberar** é só de quem assumiu (403 `ticket.not_assignee`); os outros da organização continuam respondendo.
- Para levar o apelido no erro, `ApiError::with_text_param` passou a aceitar texto montado na hora (`Cow`).

## Avisos (sininho e Web Push, sem Discord)

Do usuário: chamado novo → organização; mensagem de quem abriu → quem assumiu ou, sem ninguém, a organização; mensagem da organização → quem abriu; fechado ou reaberto pela organização → quem abriu; reaberto por quem abriu → quem assumiu ou a organização (`ticket.author_reopened`, assumido). Ninguém é avisado do que fez, e quem abriu e saiu da comunidade não recebe nada. Fora do `CATALOG` do Discord (do usuário).

- Códigos `ticket.opened`, `ticket.author_replied`, `ticket.staff_replied`, `ticket.closed`, `ticket.reopened`, com `{tournament, ticket, title, player}`. O título tem o fato com o nome ("Kauê abriu o chamado #3"); o corpo é o título do chamado (assumido: é o que diz do que se trata, e o realtime.md permite corpo opcional).
- **Recarga ao vivo pelo canal `me`** (assumido): toda mudança emite `me` para a organização e para quem abriu. A página do chamado e a lista escutam `me`; o torneio inteiro não recarrega por algo que quase ninguém vê. A página do chamado também assina a comunidade, só pelo acesso perdido: quem sai ou é removido com ela aberta cai no "sem acesso" na hora (as outras mudanças da comunidade também a recarregam; é o mesmo custo das seções do torneio).
- **Esperando você** (`GET /me/organizing`, `tickets`): os abertos sem ninguém da organização ativa assumido e os assumidos por quem vê com a última mensagem de quem abriu ou reabertos por quem abriu depois dela, do que espera há mais tempo. Os que a pessoa abriu ficam de fora. Severidade `info` (assumido: é o próximo passo da organização, não um travamento).

## Imagens

Como o screenshot: bucket privado, WebP ou JPEG feito no navegador, até 2 MB, URL de upload assinada (10 minutos, uma vez), conferida por HEAD quando vai com a mensagem; leitura por URL assinada. Até 4 por mensagem (do usuário). Ir com a mensagem grava quem enviou cada imagem, quando e de qual IP e navegador em `upload_records`. O upload é pedido sem mensagem (`POST .../tickets/uploads`) e os ids vão com o chamado ou a resposta. Vale o upload cuja URL já venceu, se o arquivo chegou enquanto ela valia (como no screenshot): quem escreve uma mensagem longa depois de anexar não perde as imagens; a rotina tira os nunca usados depois de um dia. Tabela, fila de exclusão (`ticket_image_deletions`, prefixo `tickets/`) e rotina diária próprias: tira os uploads nunca usados depois de um dia e apaga do bucket. Sem bucket, os chamados vão sem imagens (`GET /tickets/settings`).

## Limites (assumidos)

Os pedidos da mesma pessoa contam os limites um de cada vez: cada um trava a participação dela na comunidade (`tenant_members`, `for no key update`) antes de contar.

- **3 chamados abertos por pessoa por torneio**: quem tem mais a dizer escreve no que já abriu. Reabrir pela própria pessoa conta; pela organização, não.
- **20 mensagens por hora** de quem não é da organização, nos chamados da comunidade (abrir conta uma), contadas no banco: cada uma avisa alguém da organização. A organização não tem limite.
- **30 uploads por hora** por pessoa, em todas as comunidades, contados como os do screenshot (`ticket_upload_counts`).
