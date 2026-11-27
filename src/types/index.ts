export type FileEntry = {
  name: string;
  path: string;
  isDir: boolean;
  size: number;
  modified: number | null;
  kind: string;
  hidden: boolean;
  lockedBy: string | null;
};

export type Properties = {
  name: string;
  path: string;
  kind: string;
  isDir: boolean;
  size: number;
  created: number | null;
  modified: number | null;
  readonly: boolean;
  hidden: boolean;
  lockedBy: string | null;
};

export type SessionInfo = {
  id: string;
  name: string;
  address: string;
  state: string;
};

export type ViewMode = "grid" | "list";
