import type { ReactNode } from "react";
import { fileExt } from "../lib/format";

type IconProps = { size?: number };

function Svg({ size = 18, children }: IconProps & { children: ReactNode }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.8"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

export const ChevronLeft = (p: IconProps) => (
  <Svg {...p}><path d="M15 5l-7 7 7 7" /></Svg>
);
export const ChevronRight = (p: IconProps) => (
  <Svg {...p}><path d="M9 5l7 7-7 7" /></Svg>
);
export const SearchIcon = (p: IconProps) => (
  <Svg {...p}><circle cx="11" cy="11" r="6" /><path d="M20 20l-4.5-4.5" /></Svg>
);
export const GridIcon = (p: IconProps) => (
  <Svg {...p}>
    <rect x="4" y="4" width="6" height="6" rx="1" /><rect x="14" y="4" width="6" height="6" rx="1" />
    <rect x="4" y="14" width="6" height="6" rx="1" /><rect x="14" y="14" width="6" height="6" rx="1" />
  </Svg>
);
export const ListIcon = (p: IconProps) => (
  <Svg {...p}><path d="M4 7h16M4 12h16M4 17h16" /></Svg>
);
export const PlusIcon = (p: IconProps) => (
  <Svg {...p}><path d="M12 5v14M5 12h14" /></Svg>
);
export const CloudIcon = (p: IconProps) => (
  <Svg {...p}><path d="M7 18a4 4 0 010-8 5.5 5.5 0 0110.5 1.5A3.5 3.5 0 0117 18z" /></Svg>
);
export const DiskIcon = (p: IconProps) => (
  <Svg {...p}><rect x="3" y="13" width="18" height="6" rx="2" /><path d="M3 13l3-7h12l3 7" /></Svg>
);
export const HistoryIcon = (p: IconProps) => (
  <Svg {...p}><path d="M4 12a8 8 0 108-8" /><path d="M4 4v5h5" /><path d="M12 8v4l3 2" /></Svg>
);
export const MonitorIcon = (p: IconProps) => (
  <Svg {...p}><rect x="3" y="4" width="18" height="12" rx="2" /><path d="M8 20h8M12 16v4" /></Svg>
);
export const LockIcon = (p: IconProps) => (
  <Svg {...p}><rect x="5" y="11" width="14" height="9" rx="2" /><path d="M8 11V8a4 4 0 018 0v3" /></Svg>
);
export const CameraIcon = (p: IconProps) => (
  <Svg {...p}><path d="M4 8h3l2-3h6l2 3h3v11H4z" /><circle cx="12" cy="13" r="3.5" /></Svg>
);

export function FolderIcon({ size = 64 }: IconProps) {
  return (
    <svg width={size} height={(size * 50) / 64} viewBox="0 0 64 50" aria-hidden="true">
      <path
        d="M4 9a5 5 0 0 1 5-5h14l6 6h26a5 5 0 0 1 5 5v26a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5z"
        fill="var(--folder-back)"
      />
      <path
        d="M4 20a5 5 0 0 1 5-5h46a5 5 0 0 1 5 5v21a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5z"
        fill="var(--folder)"
      />
    </svg>
  );
}

export function FileIcon({ name, size = 52 }: { name: string; size?: number }) {
  const ext = fileExt(name);
  return (
    <svg width={size * 0.8} height={size} viewBox="0 0 48 60" aria-hidden="true">
      <path
        d="M6 4h26l12 12v38a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z"
        fill="var(--sheet)"
        stroke="var(--sheet-edge)"
        strokeWidth="1.5"
      />
      <path d="M32 4v12h12" fill="var(--sheet-fold)" stroke="var(--sheet-edge)" strokeWidth="1.5" />
      {size >= 40 && ext && (
        <text x="24" y="42" textAnchor="middle" fontSize="12" fontWeight="700" fill="var(--sheet-ink)">
          {ext}
        </text>
      )}
    </svg>
  );
}

export const GearIcon = (p: IconProps) => (
  <Svg {...p}>
    <circle cx="12" cy="12" r="3" />
    <path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1L7 17M17 7l2.1-2.1" />
  </Svg>
);

export const UsersIcon = (p: IconProps) => (
  <Svg {...p}>
    <circle cx="9" cy="8" r="3.2" />
    <path d="M3 20c0-3.3 2.7-6 6-6s6 2.7 6 6" />
    <circle cx="17" cy="9" r="2.5" />
    <path d="M17 14c2.5 0 4.5 2 4.5 4.5" />
  </Svg>
);

export const RefreshIcon = (p: IconProps) => (
  <Svg {...p}><path d="M20 11a8 8 0 1 0-2.3 5.7" /><path d="M20 4v7h-7" /></Svg>
);
export const UpIcon = (p: IconProps) => (
  <Svg {...p}><path d="M12 19V5M6 11l6-6 6 6" /></Svg>
);
export const HomeIcon = (p: IconProps) => (
  <Svg {...p}><path d="M4 11l8-7 8 7v9H4z" /></Svg>
);
export const DriveIcon = (p: IconProps) => (
  <Svg {...p}><rect x="3" y="7" width="18" height="10" rx="2" /><circle cx="17" cy="12" r="1" /><path d="M7 12h5" /></Svg>
);
export const NetworkIcon = (p: IconProps) => (
  <Svg {...p}><path d="M5 11a10 10 0 0 1 14 0" /><path d="M8 14.5a6 6 0 0 1 8 0" /><path d="M12 18.5h.01" /></Svg>
);
