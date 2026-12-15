import jsQR from "jsqr";

/** Lien d'invitation affiché dans le QR code : lanexplorer://adresse:port?pin=123456 */
export function parseInvitationLink(text: string): { address: string; pin: string } | null {
  const match = text.trim().match(/^lanexplorer:\/\/([^?\s]+)\?pin=(\d{6})$/);
  return match ? { address: match[1], pin: match[2] } : null;
}

/** Lit un QR code dans une image (capture d'écran, photo…). */
export async function decodeQrFromFile(file: File): Promise<string | null> {
  const bitmap = await createImageBitmap(file);
  const canvas = document.createElement("canvas");
  canvas.width = bitmap.width;
  canvas.height = bitmap.height;
  const ctx = canvas.getContext("2d");
  if (!ctx) return null;
  ctx.drawImage(bitmap, 0, 0);
  const image = ctx.getImageData(0, 0, canvas.width, canvas.height);
  return jsQR(image.data, image.width, image.height)?.data ?? null;
}
