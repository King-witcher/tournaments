/**
 * Entrega ao navegador um arquivo já baixado por `fetch`, com o nome `name`:
 * o `<a download>` só vale para o mesmo endereço do site, e um arquivo da API
 * que precisa do cookie e trata o erro vem assim.
 */
export function saveFile(blob: Blob, name: string) {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  // O Firefox antigo cancela o download se o endereço some no mesmo clique.
  setTimeout(() => URL.revokeObjectURL(url), 0);
}

/**
 * O nome do arquivo de um `Content-Disposition`
 * (`attachment; filename="x.json"`); `fallback` sem ele.
 */
export function fileNameOf(disposition: string | null, fallback: string) {
  const match = disposition?.match(/filename="([^"]+)"/);
  return match?.[1] ?? fallback;
}
