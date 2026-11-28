"use client";

import { useLocale, useTranslations } from "next-intl";
import {
  type RefObject,
  useEffect,
  useRef,
  useState,
  useTransition,
} from "react";

import { useApiErrorMessage } from "@/shared/api/use-api-error-message";
import { useFormValidity } from "@/shared/hooks/use-form-validity";
import { useIsClient } from "@/shared/hooks/use-is-client";
import {
  type EncodedScreenshot,
  encodeScreenshot,
} from "@/shared/lib/encode-screenshot";
import { FormModal } from "@/shared/ui/form-modal";
import { TextArea } from "@/shared/ui/text-area";
import { TextInput } from "@/shared/ui/text-input";
import { useFeedbackSettings } from "../hooks/use-feedback-settings";
import {
  canCaptureScreen,
  captureScreen,
  nextPaint,
} from "../lib/capture-screen";
import { sendFeedback } from "../lib/send-feedback";
import { FeedbackImages } from "./feedback-images";

/** Os limites enquanto a API não responde (os mesmos dela). */
const FALLBACK = {
  max_images: 3,
  max_bytes: 2 * 1024 * 1024,
  max_message: 5000,
  max_title: 120,
};

type Image = { id: number; encoded: EncodedScreenshot; url: string };

type Props = {
  returnFocusTo: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
  onSent: () => void;
};

/**
 * O formulário de feedback aberto (um a cada abertura): o título, os detalhes
 * (opcionais) e até 3
 * imagens, capturadas da tela, anexadas ou coladas (Ctrl+V em qualquer
 * lugar do Modal). Cada imagem vira WebP ao entrar, e a miniatura sai do
 * arquivo convertido. Para capturar, o Modal some (a captura é da página
 * embaixo dele) e volta com a miniatura, com o texto como estava.
 */
export function FeedbackDialog({ returnFocusTo, onClose, onSent }: Props) {
  const t = useTranslations("Feedback");
  const locale = useLocale() as "pt" | "es" | "en";
  const errorMessage = useApiErrorMessage();
  const settings = useFeedbackSettings();
  const limits = settings ?? FALLBACK;
  const imagesOn = settings === undefined || settings?.images_enabled === true;
  const canCapture = useIsClient() && canCaptureScreen();
  const { ref, canSubmit } = useFormValidity();
  const [title, setTitle] = useState("");
  const [message, setMessage] = useState("");
  const [images, setImages] = useState<Image[]>([]);
  const [imageError, setImageError] = useState<string>();
  const [error, setError] = useState<string>();
  const [capturing, setCapturing] = useState(false);
  const [sending, startSending] = useTransition();
  const [adding, startAdding] = useTransition();
  const nextId = useRef(1);

  // As miniaturas são endereços locais: saem da memória com o Modal.
  const shown = useRef(images);
  shown.current = images;
  useEffect(
    () => () => {
      for (const image of shown.current) URL.revokeObjectURL(image.url);
    },
    [],
  );

  const add = (files: Blob[]) => {
    // Uma leva por vez: duas juntas passariam do teto.
    if (!settings?.images_enabled || adding) return;
    const room = Math.max(limits.max_images - images.length, 0);
    const chosen = files.slice(0, room);
    const leftOut = files.length > chosen.length;
    if (chosen.length === 0) {
      if (leftOut)
        setImageError(t("errors.tooMany", { max: limits.max_images }));
      return;
    }
    if (chosen.some((file) => !file.type.startsWith("image/"))) {
      setImageError(t("errors.notImage"));
      return;
    }
    startAdding(async () => {
      const added: Image[] = [];
      for (const file of chosen) {
        const encoded = await encodeScreenshot(file, limits.max_bytes);
        if (typeof encoded === "string") {
          for (const image of added) URL.revokeObjectURL(image.url);
          setImageError(t(`errors.${encoded}`));
          return;
        }
        const url = URL.createObjectURL(encoded.blob);
        added.push({ id: nextId.current++, encoded, url });
      }
      setImageError(
        leftOut ? t("errors.tooMany", { max: limits.max_images }) : undefined,
      );
      setImages((list) => [...list, ...added]);
    });
  };

  // Colar com o foco em qualquer lugar do Modal (o texto colado segue normal).
  const addRef = useRef(add);
  addRef.current = add;
  useEffect(() => {
    if (capturing) return;
    const paste = (event: ClipboardEvent) => {
      const files = Array.from(event.clipboardData?.files ?? []).filter((f) =>
        f.type.startsWith("image/"),
      );
      if (files.length === 0) return;
      event.preventDefault();
      addRef.current(files);
    };
    document.addEventListener("paste", paste);
    return () => document.removeEventListener("paste", paste);
  }, [capturing]);

  const capture = async () => {
    setCapturing(true);
    let shot: Awaited<ReturnType<typeof captureScreen>> = "failed";
    try {
      await nextPaint();
      shot = await captureScreen();
    } finally {
      // O Modal volta sempre, com o texto como estava.
      setCapturing(false);
    }
    if (shot === "failed") setImageError(t("errors.captureFailed"));
    else if (shot !== "cancelled") add([shot]);
  };

  const remove = (id: number) => {
    const image = images.find((i) => i.id === id);
    if (image) URL.revokeObjectURL(image.url);
    setImages((list) => list.filter((i) => i.id !== id));
  };

  // Os uploads que já chegaram ao bucket, por imagem: tentar de novo depois
  // de uma falha reaproveita os que continuam pendentes.
  const uploaded = useRef(new Map<number, number>());
  const submit = () =>
    startSending(async () => {
      const result = await sendFeedback(
        title,
        message,
        locale,
        images.map((image) => ({
          encoded: image.encoded,
          uploadId: uploaded.current.get(image.id),
        })),
        (index, uploadId) => uploaded.current.set(images[index].id, uploadId),
      );
      if (result.ok) {
        onSent();
        return;
      }
      if ("local" in result) {
        setError(t(`errors.${result.local}`));
        return;
      }
      // Um upload que não vale mais: o próximo envio sobe todos de novo.
      if (result.code.startsWith("feedback.upload_")) uploaded.current.clear();
      setError(errorMessage(result.code, result.params));
    });

  if (capturing) return null;
  return (
    <FormModal
      title={t("title")}
      submitLabel={t("submit")}
      size="md"
      pending={sending}
      submitDisabled={!canSubmit || title.trim() === "" || adding}
      error={error}
      formRef={ref}
      returnFocusTo={returnFocusTo}
      onClose={onClose}
      onSubmit={submit}
    >
      <TextInput
        labelText={t("titleField")}
        required
        maxLength={limits.max_title}
        value={title}
        onChange={(event) => setTitle(event.target.value)}
      />
      <TextArea
        labelText={t("message")}
        helperText={t("messageHelper")}
        rows={5}
        maxLength={limits.max_message}
        enableCounter
        value={message}
        onChange={(event) => setMessage(event.target.value)}
      />
      {imagesOn && (
        <FeedbackImages
          images={images}
          max={limits.max_images}
          canCapture={canCapture}
          waiting={settings === undefined}
          pending={adding}
          error={imageError}
          onCapture={capture}
          onFiles={add}
          onRemove={remove}
        />
      )}
    </FormModal>
  );
}
