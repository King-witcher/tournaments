# Termos de uso e Política de privacidade

Do usuário, 28/11: dois documentos públicos, o mais breves possível e fáceis de ler por qualquer pessoa, transparentes sobre o que o site guarda e o que faz (e não faz) com isso. O site não tem fins lucrativos. "Assumido" é decisão minha, fácil de mudar. **Não é parecer jurídico**: nenhum advogado revisou os textos.

## Os documentos

- `/terms` e `/privacy`, em pt, es e en, com link no rodapé de toda página e no aceite do cadastro. Abertos a buscadores (`publicPageMetadata`).
- **Responsável** (do usuário): o nome dele, como pessoa física, porque a LGPD pede a identificação do controlador. **Contato** (do usuário): `contato@telefrag.com.br`, para pedidos sobre dados, denúncias e dúvidas. **Idade mínima** (do usuário): 13 anos, a do Discord, por onde a maioria entra; com menos de 18, um responsável precisa estar de acordo. Os três ficam em `features/legal/lib/legal-docs.ts`.
- **Uma fonte só para a página e o PDF**: o texto em `messages/<idioma>/Legal.json` e a estrutura (seções, parágrafos, listas) em `features/legal/lib/legal-content.tsx`. A página (`LegalDocument`) e o PDF (`LegalPdf`) só desenham, cada um com as suas marcas de link e destaque. Parágrafo novo: a chave nos três idiomas e uma linha na estrutura.
- **A data da versão** fica em `LEGAL_DOCS[doc].updated` e aparece no topo e no rodapé do PDF. Mudou o texto, mude a data. Os dois documentos prometem avisar no site antes de uma mudança importante valer: não há mecanismo para isso, o aviso é posto à mão quando acontecer.
- **A política descreve o que o código faz** (levantado em 28/11: tabelas, retenções, cookies, serviços). Mudou o que se guarda, por quanto tempo, quem vê ou por onde os dados passam (um serviço novo, analytics, um cookie), a política muda junto. O que ela afirma e onde conferir: sem anúncio, rastreador nem analytics (`web/package.json`); o email só aparece para a própria pessoa e para o superadmin; o IP só fica em `audit_events` (ações `account.*`, 1 ano) e na lista de scanners banidos (7 dias); screenshots saem 30 dias depois do fim do torneio; notificações e sessão, 30 dias; imagem trocada sai do bucket em até 1 dia.
- Fora da política, de propósito: a base legal por tipo de dado (uma frase cobre: execução do serviço e legítimo interesse na segurança), encarregado (agente de pequeno porte é dispensado) e a região de cada serviço ("a maior parte nos Estados Unidos").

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
