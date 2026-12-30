import type { ReactNode } from "react";

type Category = { color: string; glyph: ReactNode; extensions: string };

// Dessins dans un carré de 24 x 24.
const lines = <path d="M5 6h14M5 10h14M5 14h14M5 18h9" />;

const CATEGORIES: Category[] = [
  {
    color: "#2e9bd6",
    extensions: "png jpg jpeg gif webp bmp svg tif tiff ico heic avif raw cr2 nef",
    glyph: (<><rect x="3" y="4" width="18" height="16" rx="2" /><circle cx="9" cy="9" r="1.8" /><path d="M4 18l5-6 4 4 3-3 4 5" /></>),
  },
  {
    color: "#9b5fd6",
    extensions: "mp4 mkv avi mov webm wmv flv m4v mpg mpeg 3gp",
    glyph: (<><rect x="3" y="4" width="18" height="16" rx="2" /><path d="M10 8.5l6 3.5-6 3.5z" /></>),
  },
  {
    color: "#e8684a",
    extensions: "mp3 wav flac ogg m4a aac wma opus mid midi",
    glyph: (<><path d="M9 18V6l10-2v12" /><circle cx="7" cy="18" r="2.2" /><circle cx="17" cy="16" r="2.2" /></>),
  },
  {
    color: "#d93a3a",
    extensions: "pdf",
    glyph: <path d="M4 19c5-2 8-8 9-14 .5-2-2-2-2 0 0 6 5 10 9 10 2 0 2-2 0-2-5 0-11 2-16 6z" />,
  },
  { color: "#2b6fd1", extensions: "doc docx odt rtf pages", glyph: lines },
  {
    color: "#1f9d55",
    extensions: "xls xlsx xlsm ods csv tsv numbers",
    glyph: (<><rect x="3" y="4" width="18" height="16" rx="1" /><path d="M3 10h18M3 15h18M10 4v16" /></>),
  },
  {
    color: "#d9702b",
    extensions: "ppt pptx odp key",
    glyph: (<><rect x="3" y="4" width="18" height="12" rx="1" /><path d="M8 12V9M12 12V7M16 12v-2M12 16v4M8 20h8" /></>),
  },
  { color: "#6b7280", extensions: "txt md markdown log nfo", glyph: lines },
  {
    color: "#0f8f8f",
    extensions: "rs js jsx ts tsx py java c h cpp hpp cs go rb php swift kt lua vue json xml toml yml yaml",
    glyph: <path d="M8 7l-5 5 5 5M16 7l5 5-5 5M14 5l-4 14" />,
  },
  {
    color: "#c2571a",
    extensions: "html htm css scss",
    glyph: (<><circle cx="12" cy="12" r="9" /><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18" /></>),
  },
  {
    color: "#a87b12",
    extensions: "zip rar 7z tar gz tgz xz bz2 zst cab",
    glyph: (<><rect x="4" y="3" width="16" height="18" rx="2" /><path d="M12 3v2M12 7v2M12 11v2" /><rect x="10" y="13" width="4" height="4" /></>),
  },
  {
    color: "#475569",
    extensions: "exe msi bat cmd ps1 sh appimage desktop com run",
    glyph: (<><rect x="3" y="4" width="18" height="16" rx="2" /><path d="M3 9h18M7 13l3 2-3 2M13 17h4" /></>),
  },
  {
    color: "#8a5a2b",
    extensions: "deb rpm apk dmg pkg jar flatpak",
    glyph: <path d="M12 3l8 4v10l-8 4-8-4V7zM4 7l8 4 8-4M12 11v10" />,
  },
  {
    color: "#64748b",
    extensions: "iso img vdi vmdk vhd qcow2 ova",
    glyph: (<><circle cx="12" cy="12" r="9" /><circle cx="12" cy="12" r="2.5" /></>),
  },
  { color: "#7c3aed", extensions: "ttf otf woff woff2", glyph: <path d="M5 19L12 5l7 14M8 14h8" /> },
  {
    color: "#64748b",
    extensions: "ini cfg conf env dll sys so dat blf inf reg",
    glyph: (<><circle cx="12" cy="12" r="3.5" /><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.5 5.5l2 2M16.5 16.5l2 2M5.5 18.5l2-2M16.5 7.5l2-2" /></>),
  },
  {
    color: "#0e7490",
    extensions: "db sqlite sqlite3 sql mdb accdb",
    glyph: (<><ellipse cx="12" cy="6" rx="8" ry="3" /><path d="M4 6v12c0 4 16 4 16 0V6M4 12c0 4 16 4 16 0" /></>),
  },
  {
    color: "#c02677",
    extensions: "psd ai xcf blend fig kra indd",
    glyph: <path d="M4 20l1-5L16 4l4 4L9 19zM14 6l4 4" />,
  },
  {
    color: "#7c6f1d",
    extensions: "epub mobi azw3 cbz cbr",
    glyph: <path d="M12 6C9 4 6 4 3 5v14c3-1 6-1 9 1 3-2 6-2 9-1V5c-3-1-6-1-9 1zM12 6v14" />,
  },
  {
    color: "#475569",
    extensions: "srt vtt sub ass",
    glyph: (<><rect x="3" y="5" width="18" height="14" rx="2" /><path d="M6 15h6M14 15h4M6 11h3M11 11h7" /></>),
  },
  {
    color: "#2563eb",
    extensions: "eml msg ics vcf",
    glyph: (<><rect x="3" y="6" width="18" height="12" rx="2" /><path d="M3 8l9 6 9-6" /></>),
  },
  {
    color: "#0d9488",
    extensions: "stl obj fbx gltf glb 3ds",
    glyph: <path d="M12 3l8 5v8l-8 5-8-5V8zM4 8l8 5 8-5M12 13v8" />,
  },
  {
    color: "#b45309",
    extensions: "pem crt cer pfx p12 pub",
    glyph: (<><circle cx="8" cy="12" r="4" /><path d="M12 12h9M18 12v4M21 12v3" /></>),
  },
  {
    color: "#2563eb",
    extensions: "lnk url torrent",
    glyph: <path d="M10 14l8-8M12 6h6v6M10 6H5v13h13v-5" />,
  },
];

const BY_EXTENSION = new Map<string, Category>(
  CATEGORIES.flatMap((c) => c.extensions.split(" ").map((e) => [e, c] as const)),
);

export function FileIcon({ name, size = 52 }: { name: string; size?: number }) {
  const dot = name.lastIndexOf(".");
  const ext = dot > 0 ? name.slice(dot + 1).toLowerCase() : "";
  const category = BY_EXTENSION.get(ext);
  const color = category?.color ?? "#8a94a6";
  const small = size < 32;

  return (
    <svg width={size * 0.8} height={size} viewBox="0 0 48 60" aria-hidden="true">
      <path
        d="M6 4h26l12 12v38a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z"
        fill="var(--sheet)"
        stroke="var(--sheet-edge)"
        strokeWidth="1.5"
      />
      <path d="M32 4v12h12" fill="var(--sheet-fold)" stroke="var(--sheet-edge)" strokeWidth="1.5" />
      <g
        transform={small ? "translate(6 17) scale(1.5)" : "translate(12 15)"}
        fill="none"
        stroke={color}
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        {category ? category.glyph : lines}
      </g>
      {!small && ext !== "" && (
        <>
          <rect x="7" y="42" width="34" height="11" rx="2" fill={color} />
          <text x="24" y="50.5" textAnchor="middle" fontSize="9" fontWeight="700" fill="#fff">
            {ext.slice(0, 4).toUpperCase()}
          </text>
        </>
      )}
    </svg>
  );
}
