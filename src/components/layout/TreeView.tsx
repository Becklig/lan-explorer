import { useEffect, useState, type ReactNode } from "react";
import { api } from "../../lib/tauri";
import type { FileEntry } from "../../types";
import { ChevronRight, FolderIcon } from "../icons";

type Props = {
  path: string;
  label: string;
  icon: ReactNode;
  depth: number;
  current: string;
  session: string | null;
  refreshKey: number;
  onNavigate: (path: string) => void;
};

export function TreeNode({ path, label, icon, depth, current, session, refreshKey, onNavigate }: Props) {
  const [open, setOpen] = useState(false);
  const [children, setChildren] = useState<FileEntry[]>([]);

  useEffect(() => {
    if (!open) return;
    api
      .listDir(path, session)
      .then((list) => setChildren(list.filter((e) => e.isDir && !e.hidden)))
      .catch(() => setChildren([]));
  }, [open, path, session, refreshKey]);

  return (
    <li>
      <div
        className={"tree-row" + (current === path ? " active" : "")}
        style={{ paddingLeft: 6 + depth * 14 }}
        role="button"
        tabIndex={0}
        onClick={() => onNavigate(path)}
        onKeyDown={(e) => {
          if (e.key === "Enter") onNavigate(path);
        }}
      >
        <button
          type="button"
          className="twisty"
          aria-label={open ? "Replier" : "Déplier"}
          aria-expanded={open}
          onClick={(e) => {
            e.stopPropagation();
            setOpen((o) => !o);
          }}
        >
          <ChevronRight size={14} />
        </button>
        {icon}
        <span className="tree-name">{label}</span>
      </div>
      {open && children.length > 0 && (
        <ul>
          {children.map((c) => (
            <TreeNode
              key={c.path}
              path={c.path}
              label={c.name}
              icon={<FolderIcon size={16} />}
              depth={depth + 1}
              current={current}
              session={session}
              refreshKey={refreshKey}
              onNavigate={onNavigate}
            />
          ))}
        </ul>
      )}
    </li>
  );
}
