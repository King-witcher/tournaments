# Administração do site e feedback

O superadmin, o feedback que quem entrou manda pelo cabeçalho e a área `/admin` (27/11). "Do usuário" é decisão dele; "assumido" é minha, fácil de mudar. Migration `20261224000000_admin_feedback`.

## Superadmin

- **Do usuário**: coluna `users.is_superadmin`, ligada só por SQL manual (nenhuma rota a muda): `update users set is_superadmin = true where id = ...`.
- O extractor `SuperAdmin` (`auth/super_admin.rs`, sobre `CurrentUser`) protege toda rota `/admin/...`. Quem não é, ou não entrou, recebe **404 sem corpo**, a resposta de uma rota que não existe (do usuário: não revela a área). O `/me` traz `is_superadmin`, e só com ele o painel da pessoa mostra "Administração".
- A página `/admin` para quem não é: o mesmo "não encontrado" de qualquer endereço (`notFound()` no `AdminGate`). Enquanto a sessão carrega, o esqueleto da página sem o menu, que diria que a área existe (assumido).
- Conta excluída não vale como superadmin (o `CurrentUser` a ignora); a coluna fica como estava (assumido: o anonimizar não a limpa).

## Feedback

- **Do usuário**, no estilo do widget do Sentry: ícone no cabeçalho (o `Chat` do Carbon, entre o sininho e a pessoa, só com sessão; o ícone é assumido), `FormModal` com a mensagem (obrigatória, até 5000 caracteres) e até 3 imagens: "Capturar esta tela" (`getDisplayMedia` com `preferCurrentTab`, um quadro e as tracks encerradas na hora; o Modal some durante a captura e volta com a miniatura e o texto), anexar arquivo e colar (Ctrl+V em qualquer lugar do Modal). Miniaturas removíveis antes de enviar. O botão de captura só aparece onde a função existe (não no celular), e a dica de colar junto dele (assumido).
- **Contexto guardado junto** (do usuário): a página (`location.pathname`, guardada sem o idioma, sem query e sem os tokens das duas rotas do front que têm token no caminho: `/veto/[token]`, que dá a gestão da sala, e `/invite/[token]`; assumido), o idioma, o user agent (do cabeçalho do pedido, não do corpo: assumido), o tamanho da janela e o tema que a tela mostra. A comunidade e o torneio saem do caminho no servidor (`/{comunidade}/{torneio}/...`, conferidos no banco), não de um slug mandado; a página guarda os ids, que viram nulos se eles forem apagados (o caminho fica). O texto do formulário avisa que esses dados vão junto (assumido).
- **Imagens**: o bucket privado dos screenshots (`S3_PRIVATE_BUCKET`), com tabela e fila próprias (`feedback_images`, `feedback_image_deletions`: os checks das de screenshot só aceitam `screenshots/...`). Objeto `feedback/<aleatório>.<webp|jpg>`, sem pastas (assumido: o feedback ainda não existe quando o upload é pedido). Mesmo fluxo do screenshot, com uma diferença: os uploads são pedidos antes (`POST /feedback/uploads`, pendentes, com `feedback_id` nulo) e o `POST /feedback` confere cada um por HEAD e os anexa, na ordem, na mesma transação do feedback. 2 MB por imagem, convertida no navegador pelo `encode-screenshot` (agora em `shared/lib`). Sem bucket, só o texto (`GET /feedback/settings`, pública, diz).
- **Limites** (assumidos, os números do brief): 5 feedbacks por pessoa por hora, em memória (`WindowLimit`, `feedback.too_many` com os minutos), e 15 URLs de upload por pessoa por hora (as imagens de cinco feedbacks), contadas no banco como as dos screenshots (`feedback_upload_counts`, `feedback.too_many_uploads`). O envio conta no limite antes de conferir as imagens (nenhum HEAD de quem já passou dele), e o pedido de upload confere, sem contar, se o envio passaria: imagem de feedback que vai ser recusado nem sobe. Tentar de novo depois de uma falha reaproveita os uploads já feitos (o front guarda os ids); se a API diz que um não vale mais (`feedback.upload_*`), a próxima tentativa sobe todos de novo.
- **Envio deu certo**: o Modal fecha, o foco volta ao botão e o `Toast` "Feedback enviado." confirma (assumido: o envio não muda a página, como o "copiado"; um `InlineNotification` não teria onde ficar).
- **Rotina de hora em hora** no agendador (assumido; a dos screenshots é diária): apaga os uploads não usados em 3 horas (a URL vale 10 minutos) e as contagens das horas passadas, e esvazia a fila, cada objeto só depois de a URL de upload dele vencer. Diária, o pendente ficaria até 27 horas; a passada sem nada custa três queries por hora e nenhuma ida ao bucket.
- **Conta excluída** (do usuário): o feedback fica, sem o autor. Um trigger no `deleted_at` de `users` (o anonimizar) zera o autor e quem assumiu, e apaga os uploads pendentes dela (para a fila). Na tela, "Conta excluída". Quem enviou cada imagem fica no rastro (`upload_records`, gravado no envio com o IP e o navegador; `deletion.md`, "Rastro depois da exclusão").

## Tratamento em `/admin/feedback`

- **Do usuário**: lista (`DataTable`, filtro por estado, do mais novo, 25 por página pela API) e detalhe com a mensagem, as imagens (URL de leitura assinada, abrem em tamanho real numa aba nova), o contexto numa `StructuredList` e o autor com link (veja abaixo). Estados Novo, Visto e Arquivado, com troca manual (no ⋯: arquivar, desarquivar, marcar como novo de novo).
- **Abrir o detalhe marca Visto** (assumido): a página, depois de chegar ao navegador, chama `POST /admin/feedback/{id}/seen` quando o feedback é novo e recarrega; o `GET` não tem efeito (o prefetch de um link nunca marca nada).
- **Filtro padrão: os abertos** (novos e vistos; assumido); as outras opções são novos, vistos, arquivados e todos, num `Select`.
- **Nota interna** editável, com o próprio "Salvar nota"; vazia tira a nota. Última gravação vale (assumido: sem conferência de quem mudou antes).
- **Assumir** (do usuário: evitar a "race condition humana"): a linha travada (`select ... for update`) e `update ... where assignee_id is null`; quem chega junto espera o outro gravar e recebe 409 `feedback.already_assigned` com o nome de quem ganhou (`name`, texto: o `ApiError` passou a aceitar parâmetro de texto qualquer, não só `&'static str`). A tela mostra embaixo do botão, que trava, e recarrega com o nome no cabeçalho. **Qualquer superadmin libera** (da revisão: quem assumiu pode perder o superadmin, e o feedback ficaria preso); o de outra pessoa pede confirmação dizendo de quem é. Assumir de novo o que já é seu responde 200.
- **Links do contexto** (assumido): as páginas da comunidade, do torneio e da pessoa só abrem para membros, e o superadmin de fora cairia no "não encontrado". Então o autor leva às Contas e a comunidade às Comunidades da administração, filtradas por ele (`?q=`); a página e o torneio ficam em texto. A lista de comunidades também não tem link.
- **Excluir** pelo ⋯, com a confirmação; as imagens saem do bucket pela fila.
- Sem tempo real: outra pessoa assumindo não muda a página aberta até o próximo clique ou recarga (assumido; o 409 cobre o conflito).

## Comunidades, contas e scanners

- **Do usuário**: comunidades e contas só para leitura, com busca e paginação. Comunidades: nome, endereço, dono, membros ativos, torneios, criação e a exclusão agendada. Contas: nome (com a etiqueta "Superadmin"), id, logins (Discord, Google, senha), email, as comunidades em que é membro ativo (os nomes) e a criação; as excluídas aparecem como "Conta excluída".
- **Busca** (assumido): por parte do nome ou do endereço (comunidades) e do nome ou do email, ou o id inteiro (contas), sem diferença de maiúsculas (`strpos` em minúsculas, sem os curingas do `like`), a cada pausa de 400 ms na digitação, no endereço (`?q=&page=`).
- **Scanners** (do usuário): a lista dos banimentos de agora (o IP ou o bloco /64, e até quando), paginada na API (25 por página: podem ser até 50 mil, ordenados em memória a cada pedido), e "Tirar banimento" com confirmação. O ban não guarda o motivo nem quando foi (só o fim; todo ban dura 7 dias), então a lista não mostra. Tirar vale na hora na API; o proxy do front relê a lista a cada 5 minutos e até lá pode barrar o IP nas páginas (o Modal diz).

## Email posto pela administração (27/11)

Para dar acesso a quem ficou de fora (o Discord bloqueando o login, ou a caixa do email perdida). Código em `auth/email_grant.rs`; rota `POST /admin/accounts/{user_id}/email` e a página `/email/grant#token`.

- **Do usuário**: o superadmin digita o endereço ("Pôr email" ou "Trocar email" na linha da conta, num `FormModal`), e ele recebe um link. O email só vai para a conta quando o link é aberto, e abrir já entra nela (com a senha nova opcional, recolhida, como em entrar por email). Um endereço digitado errado não muda nada sem o clique de quem o recebe. O link vale **24 horas** (a administração combina com a pessoa por outro canal, e ela pode ver o email horas depois); um novo derruba o anterior. Vale **também para trocar** o email de quem já tem: o endereço de antes recebe um aviso próprio (`EmailChangedByAdmin`), que diz que foi a administração.
- O link só vale se a conta ainda tem o email de quando ele saiu (`before` no Redis, conferido sob `for update`): se a pessoa pôs, trocou ou tirou o email nesse meio tempo, a mudança dela fica e o link responde 410 `auth.link_expired`. Conta excluída também (assumido).
- Sem código no email (só o link): antes de o email ser da conta, não há onde digitá-lo (assumido).
- Recusas para o superadmin sem esconder nada: `auth.email_taken` (de outra conta) e `auth.email_unchanged` na hora, `admin.account_not_found` e `admin.account_deleted`. Passa pela espera de 60 s por endereço e pelo teto do dia (`Mail::reserve`), não pelos limites por IP e por conta (assumido: só superadmin chega aqui).
- Confirmar derruba o que estava pendente de entrar por email e de troca de email (iam para o endereço de antes). Sem senha nova, as outras sessões ficam (assumido; com ela, saem todas, como em entrar por email). Quem mandou e quem confirmou ficam só no log (`admin_id`, `user_id`; assumido, sem tabela de auditoria).
- Feito, o Modal fecha e o toast diz para onde o link foi; a lista não muda até a pessoa abrir.

## Conta criada pela administração (28/11)

Para quem não quer dar email ou passar pelo cadastro. Código em `auth/admin_signup.rs`; rota `POST /admin/accounts` e "Criar conta" no topo de `/admin/accounts` (`FormModal` com nome, email, senha e a senha repetida).

- **Do usuário**: email e senha, com o email já confirmado e sem mandar nada a ele, que pode ser inventado.
- O email entra só pelo formato (`Mail::canonical`): domínio descartável passa, porque nada é mandado. A senha segue a regra de sempre (8 a 128).
- **Domínio reservado não recebe** (assumido): endereço em `.invalid`, `.test`, `.example` ou `.localhost` passa pelas reservas do `Mail` sem limite e o envio sai como feito sem ir ao Resend (aviso de senha trocada, entrar por email, lembrete de exclusão). Mandar a um endereço inventado volta como devolução, e devolução demais pesa na conta do Resend. O campo sugere `.invalid`; um inventado em domínio real (`@gmail.com`) ainda é mandado. O `example.com` fica de fora porque os testes de rota o usam como endereço que recebe.
- Sem aceite dos Termos de uso (`terms_accepted_at` nulo, como nas contas de antes; assumido): quem aceitou não foi a pessoa. Nada pede o aceite depois.
- Auditoria: `account.created` com `method` `admin` e o superadmin como quem agiu, sem IP e navegador (seriam os dele no histórico da conta; assumido). Quem criou não entra na conta; entrega a senha por outro canal.
- O idioma da conta é o da tela de quem cria (assumido; a pessoa troca no perfil).
