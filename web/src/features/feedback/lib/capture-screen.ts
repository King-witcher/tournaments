/**
 * O navegador deixa capturar a tela (`getDisplayMedia`): os de computador.
 * No celular a função não existe, e o botão nem aparece.
 */
export function canCaptureScreen() {
  return (
    typeof navigator !== "undefined" &&
    typeof navigator.mediaDevices?.getDisplayMedia === "function"
  );
}

/** Espera o navegador pintar a tela de novo (o Modal fechado). */
export function nextPaint() {
  return new Promise<void>((resolve) =>
    requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
  );
}

/** Quanto esperar o primeiro quadro antes de desistir. */
const FRAME_TIMEOUT_MS = 3000;

type Outcome = "frame" | "ended" | "timeout";

/**
 * O primeiro quadro do vídeo, o fim do compartilhamento ("Parar
 * compartilhamento") ou o tempo esgotado, o que vier antes: o vídeo fora do
 * DOM pode nunca mostrar quadro, e a captura não pode prender o Modal.
 */
function firstFrame(video: HTMLVideoElement, track: MediaStreamTrack) {
  return new Promise<Outcome>((resolve) => {
    const timer = setTimeout(() => resolve("timeout"), FRAME_TIMEOUT_MS);
    const done = (outcome: Outcome) => {
      clearTimeout(timer);
      resolve(outcome);
    };
    track.addEventListener("ended", () => done("ended"), { once: true });
    video
      .play()
      .then(() => {
        if ("requestVideoFrameCallback" in video) {
          video.requestVideoFrameCallback(() => done("frame"));
        } else {
          setTimeout(() => done("frame"), 150);
        }
      })
      .catch(() => done("timeout"));
  });
}

/**
 * Um quadro da tela, como PNG: pede ao navegador para compartilhar, de
 * preferência esta aba (`preferCurrentTab`, no Chrome), desenha o primeiro
 * quadro num canvas e encerra o compartilhamento na hora, aconteça o que
 * acontecer. `cancelled`: a pessoa recusou, fechou a escolha ou parou o
 * compartilhamento antes do quadro. Quem chama esconde o Modal antes.
 */
export async function captureScreen(): Promise<Blob | "cancelled" | "failed"> {
  let stream: MediaStream;
  try {
    stream = await navigator.mediaDevices.getDisplayMedia({
      video: { displaySurface: "browser" },
      audio: false,
      // Do Chrome, fora do tipo do TypeScript.
      preferCurrentTab: true,
      selfBrowserSurface: "include",
    } as DisplayMediaStreamOptions);
  } catch (error) {
    return error instanceof DOMException && error.name === "NotAllowedError"
      ? "cancelled"
      : "failed";
  }
  try {
    const [track] = stream.getVideoTracks();
    if (!track) return "failed";
    const video = document.createElement("video");
    video.muted = true;
    video.playsInline = true;
    video.srcObject = stream;
    const outcome = await firstFrame(video, track);
    if (outcome === "ended") return "cancelled";
    const canvas = document.createElement("canvas");
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    const context = canvas.getContext("2d");
    if (!context || !canvas.width || !canvas.height) return "failed";
    context.drawImage(video, 0, 0);
    const blob = await new Promise<Blob | null>((resolve) =>
      canvas.toBlob(resolve, "image/png"),
    );
    return blob ?? "failed";
  } catch {
    return "failed";
  } finally {
    for (const track of stream.getTracks()) track.stop();
  }
}
