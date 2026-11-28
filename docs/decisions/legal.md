# Termos de uso e Política de privacidade

Do usuário, 28/11: dois documentos públicos, o mais breves possível e fáceis de ler por qualquer pessoa, transparentes sobre o que o site guarda e o que faz (e não faz) com isso. O site não tem fins lucrativos. "Assumido" é decisão minha, fácil de mudar. **Não é parecer jurídico**: nenhum advogado revisou os textos.

## Os documentos

- `/terms` e `/privacy`, em pt, es e en, com link no rodapé de toda página e no aceite do cadastro. Abertos a buscadores (`publicPageMetadata`).
- **Responsável** (do usuário): o nome dele, como pessoa física, porque a LGPD pede a identificação do controlador. **Contato** (do usuário): `contato@telefrag.com.br`, para pedidos sobre dados, denúncias e dúvidas. **Idade mínima** (do usuário): 13 anos, a do Discord, por onde a maioria entra; com menos de 18, um responsável precisa estar de acordo. Os três ficam em `features/legal/lib/legal-docs.ts`.
- **Uma fonte só para a página e o PDF**: o texto em `messages/<idioma>/Legal.json` e a estrutura (seções, parágrafos, listas) em `features/legal/lib/legal-content.tsx`. A página (`LegalDocument`) e o PDF (`LegalPdf`) só desenham, cada um com as suas marcas de link e destaque. Parágrafo novo: a chave nos três idiomas e uma linha na estrutura.
- **A data da versão** fica em `LEGAL_DOCS[doc].updated` e aparece no topo e no rodapé do PDF. Mudou o texto, mude a data. Os dois documentos prometem avisar no site antes de uma mudança importante valer: não há mecanismo para isso, o aviso é posto à mão quando acontecer.
- **A política descreve o que o código faz** (levantado em 28/11: tabelas, retenções, cookies, serviços). Mudou o que se guarda, por quanto tempo, quem vê ou por onde os dados passam (um serviço novo, analytics, um cookie), a política muda junto. O que ela afirma e onde conferir: sem anúncio, rastreador nem analytics (`web/package.json`); o email só aparece para a própria pessoa e para o superadmin; o IP só fica em `audit_events` (ações `account.*`, 1 ano) e na lista de scanners banidos (7 dias); screenshots saem 2 anos depois do fim do torneio; notificações e sessão, 30 dias; imagem trocada sai do bucket em até 1 dia. Em "Seus direitos", a cópia dos dados é baixada em Conta › Seus dados (`/account/data`, link direto na página e no PDF), sem pedir por email; o email de contato fica para o resto.
- Fora da política, de propósito: a base legal por tipo de dado (uma frase cobre: execução do serviço e legítimo interesse na segurança), encarregado (agente de pequeno porte é dispensado) e a região de cada serviço ("a maior parte nos Estados Unidos").

## Cópia dos dados

Do usuário, 28/11: a pessoa baixa sozinha uma cópia do que o site guarda sobre ela, sem mandar email, e a política leva direto ao lugar, de um jeito que qualquer um entenda. O resto é assumido.

- **Onde**: Conta › Seus dados (`/account/data`), uma página própria no menu da conta, com o que vem no arquivo em linguagem leiga e o botão "Baixar meus dados". A política aponta para ela em "Seus direitos" ("Baixar uma cópia"), e o item "O resto" não fala mais em pedir cópia.
- **O arquivo**: `GET /me/export` (módulo `data_export`) devolve um JSON indentado, gerado na hora, `telefrag-dados-<dia em UTC>.json` (`datos`/`data` no idioma da conta), com uma lista por assunto e chaves em inglês. No topo, a frase que explica o arquivo (no idioma da conta, como os emails), a hora e até quando valem os links privados. JSON e não CSV ou PDF: o conteúdo é aninhado (comunidade → torneio → série) e é o formato que a portabilidade da LGPD espera; a página diz que abre em qualquer editor de texto.
- **O que entra**: tudo que o schema liga à pessoa (conta, logins, sessões da memória, os `account.*` dela com IP e navegador, o resto que ela fez no registro de auditoria só com ação, data e onde, comunidades com rating e histórico, inscrições e times, séries do time dela, partidas que jogou, eventos de série que ela causou com o comentário, veto e campeões dela, capturas, chamados que abriu e mensagens que escreveu, feedback, notificações, push e salas de veto que criou). Fica de fora: o hash da senha (só a data dela), as chaves do push, os links das salas de veto (são o acesso), a nota e o responsável da administração no feedback e os uploads pendentes. De outras pessoas, só o que explica o registro: nomes da comunidade e do torneio e o adversário pelo nome do time ou apelido do capitão.
- **Imagens como link, sem zip**: a foto pelo CDN; capturas e anexos de chamado e de feedback com a URL assinada de sempre, que vale de 1 a 2 horas (a assinatura começa na hora cheia), e o arquivo diz até quando. Zip pediria baixar do bucket na API, que roda no plano grátis.
- **Limite**: 5 por hora por conta, em memória (`state.limits`), 429 `data_export.rate_limited {minutes}`: cada pedido são 18 queries numa transação `repeatable read`. Cada cópia vai ao registro como `account.data_exported`, gravado antes da leitura, então o próprio pedido sai no arquivo.
- **Download**: o botão baixa por `fetch` (com o cookie), para mostrar o andamento e o erro embaixo dele, e lê o nome do `Content-Disposition`, que o CORS expõe.

## Aceite

- **Checkbox em todos os caminhos** (do usuário): a conta só nasce com "Tenho 13 anos ou mais e aceito os Termos de uso" marcado. É o `Checkbox` do Carbon (`TermsCheckbox`), desmarcado, depois dos campos e antes do botão, que fica desabilitado até lá; a API confere de novo (`accept_terms`, 422 `auth.terms_required`).
- A Política de privacidade fica na linha de ajuda do checkbox, fora do aceite (assumido): ela informa, e o tratamento não depende de consentimento. Os dois links abrem em outra aba, para o formulário não se perder.
- **Cadastro por email**: o checkbox no formulário, e `accept_terms` no `POST /auth/signup`.
- **Discord e Google**: o botão é o mesmo para quem já tem conta, então o aceite não cabe antes dele. `POST /auth/{provedor}/login` não cria mais conta: para a identidade sem conta, responde 202 com `signup_token` e o nome que a conta teria, e guarda quem entrou no Redis por 10 minutos (`provider_signup:{hash do token}`, uso único). A página de callback mostra o aceite ali mesmo (`ProviderSignupForm`), e `POST /auth/signup/provider` cria a conta e a sessão. Quem não aceita não deixa nada no banco. Custo: um `SET` e um `GETDEL` por conta nova.
- **O registro**: `users.terms_accepted_at`. Nulo é conta de antes dos termos. Sem número de versão (assumido): o texto de cada data está no histórico do repositório, que é público.
- **Contas de antes não são perguntadas** (assumido): os termos dizem que continuar usando é aceitar. Se uma versão futura pedir aceite de novo, falta a tela (um aviso para quem tem `terms_accepted_at` anterior à data da versão).

## PDF

- `/legal/<arquivo>.pdf`, um por documento e idioma, com o nome que a pessoa vê ao baixar (`telefrag-termos-de-uso.pdf`). Fora do `[locale]`: o idioma está no nome. `legal` entrou nos slugs reservados de comunidade.
- Gerado no build pelo `@react-pdf/renderer` (`renderLegalPdf`, com `use cache`), do mesmo conteúdo da página: não há PDF no repositório para ficar velho. Alternativas descartadas: imprimir a página (`window.print` não baixa nada, e no celular é ruim) e PDF commitado (desatualiza sem ninguém ver).
- **Estilo**: o Carbon no papel, não na tela. IBM Plex Sans, as cores do tema claro (`text-primary`, `text-secondary`, `border-subtle`, `link-primary`), a escala de espaço em pontos, travessão como marcador de lista (o do Carbon), sem fundo nem enfeite, para imprimir. A4, com o que é, de quando e a página no rodapé de cada folha.
- A fonte vem do `@fontsource/ibm-plex-sans` em WOFF: o react-pdf não lê o WOFF2 do `next/font`. Sem ligaduras, para a busca e a cópia do texto não perderem letra.
- No react-pdf 4.9, o elemento `fixed` preso pelo `bottom` some numa página que quebra: o rodapé usa `top`.
