import type { ReactNode } from "react";

const STYLES: Record<string, { color: string; shape: ReactNode }> = {
  desktop: {
    color: "#3b9be8",
    shape: (<><rect x="3" y="4" width="18" height="12" rx="2" /><path d="M8 20h8M12 16v4" /></>),
  },
  downloads: { color: "#2fb673", shape: <path d="M12 4v12M7 11l5 5 5-5M5 20h14" /> },
  documents: { color: "#8a94a6", shape: <path d="M6 3h9l4 4v14H6zM9 12h7M9 16h7" /> },
  pictures: {
    color: "#3aa0d8",
    shape: (<><rect x="3" y="5" width="18" height="14" rx="2" /><circle cx="9" cy="10" r="1.5" /><path d="M5 17l5-5 4 4 2-2 3 3" /></>),
  },
  music: {
    color: "#e8684a",
    shape: (<><path d="M9 18V6l10-2v12" /><circle cx="7" cy="18" r="2" /><circle cx="17" cy="16" r="2" /></>),
  },
  videos: {
    color: "#9b6ad6",
    shape: (<><rect x="3" y="5" width="18" height="14" rx="2" /><path d="M10 9l5 3-5 3z" /></>),
  },
};

export function PlaceIcon({ id, size = 16 }: { id: string; size?: number }) {
  const style = STYLES[id] ?? STYLES.documents;
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke={style.color}
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {style.shape}
    </svg>
  );
}
