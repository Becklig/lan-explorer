import { useEffect, useRef } from "react";
import jsQR from "jsqr";

type Props = {
  onResult: (text: string) => void;
  onError: (message: string) => void;
};

const FALLBACK = "Utilisez l'import d'image ou collez le lien d'invitation.";

export function QrScanner({ onResult, onError }: Props) {
  const videoRef = useRef<HTMLVideoElement>(null);
  const callbacks = useRef({ onResult, onError });

  useEffect(() => {
    callbacks.current = { onResult, onError };
  });

  useEffect(() => {
    const holder: { stream: MediaStream | null; stopped: boolean; frame: number } = {
      stream: null,
      stopped: false,
      frame: 0,
    };
    const canvas = document.createElement("canvas");
    const ctx = canvas.getContext("2d", { willReadFrequently: true });

    const stop = () => {
      holder.stopped = true;
      cancelAnimationFrame(holder.frame);
      if (holder.stream) holder.stream.getTracks().forEach((track) => track.stop());
    };

    const start = async () => {
      if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
        callbacks.current.onError(`La caméra n'est pas disponible dans cette fenêtre. ${FALLBACK}`);
        return;
      }
      try {
        holder.stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "environment" } });
      } catch {
        callbacks.current.onError(`Impossible d'accéder à la caméra. ${FALLBACK}`);
        return;
      }
      const video = videoRef.current;
      if (holder.stopped || !video) {
        stop();
        return;
      }
      video.srcObject = holder.stream;
      try {
        await video.play();
      } catch {
        /* lecture automatique refusée : le flux reste attaché */
      }

      const tick = () => {
        if (holder.stopped || !ctx) return;
        if (video.readyState === video.HAVE_ENOUGH_DATA && video.videoWidth > 0) {
          canvas.width = video.videoWidth;
          canvas.height = video.videoHeight;
          ctx.drawImage(video, 0, 0);
          const image = ctx.getImageData(0, 0, canvas.width, canvas.height);
          const code = jsQR(image.data, image.width, image.height);
          if (code) {
            stop();
            callbacks.current.onResult(code.data);
            return;
          }
        }
        holder.frame = requestAnimationFrame(tick);
      };
      tick();
    };

    void start();
    return stop;
  }, []);

  return (
    <div className="scanner">
      <video ref={videoRef} muted playsInline />
      <p className="muted">Présentez le QR code devant la caméra.</p>
    </div>
  );
}
