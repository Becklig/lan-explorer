const UNITS = ["o", "Ko", "Mo", "Go", "To"];

export function formatSize(bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit++;
  }
  const text = value.toLocaleString("fr-FR", { maximumFractionDigits: unit === 0 ? 0 : 1 });
  return `${text} ${UNITS[unit]}`;
}

export function formatSizeExact(bytes: number): string {
  return `${formatSize(bytes)} (${bytes.toLocaleString("fr-FR")} octets)`;
}

export function formatDate(secs: number | null): string {
  if (secs === null) return "—";
  return new Date(secs * 1000).toLocaleString("fr-FR", {
    day: "numeric",
    month: "long",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function formatDateShort(secs: number | null): string {
  if (secs === null) return "—";
  return new Date(secs * 1000).toLocaleDateString("fr-FR", {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
}

const KIND_LABELS: Record<string, string> = {
  folder: "Dossier",
  rust: "Fichier Rust",
  markdown: "Document Markdown",
  text: "Fichier texte",
  pdf: "Document PDF",
  image: "Image",
  video: "Vidéo",
  audio: "Audio",
  archive: "Archive",
  code: "Code source",
  file: "Fichier",
};

export function kindLabel(kind: string): string {
  return KIND_LABELS[kind] ?? "Fichier";
}

export function fileExt(name: string): string {
  const i = name.lastIndexOf(".");
  return i > 0 ? name.slice(i + 1).toUpperCase().slice(0, 4) : "";
}

const ACTION_LABELS: Record<string, string> = {
  create: "a ajouté",
  mkdir: "a créé le dossier",
  modify: "a modifié",
  delete: "a supprimé",
};

/** Verbe d'une action du journal d'activité. */
export function actionLabel(action: string): string {
  return ACTION_LABELS[action] ?? action;
}
