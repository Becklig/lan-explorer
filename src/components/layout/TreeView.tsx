import { useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import type { FileEntry } from "../../types";
import { ChevronRight, FolderIcon } from "../icons";

type NodeProps = {
  entry: FileEntry;
  depth: number;
  current: string;
  session: string | null;
  onNavigate: (path: string) => void;
};

function TreeNode({ entry, depth, current, session, onNavigate }: NodeProps) {
  const [open, setOpen] = useState(false);
  const [children, setChildren] = useState<FileEntry[] | null>(null);

  const toggle = async () => {
    if (!open && children === null) {
      try {
        const list = await api.listDir(entry.path, session);
        setChildren(list.filter((e) => e.isDir && !e.hidden));
      } catch {
        setChildren([]);
      }
    }
    setOpen((o) => !o);
  };

  return (
    <li>
      <div
        className={"tree-row" + (current === entry.path ? " active" : "")}
        style={{ paddingLeft: 6 + depth * 14 }}
        role="button"
        tabIndex={0}
        onClick={() => onNavigate(entry.path)}
        onKeyDown={(e) => {
          if (e.key === "Enter") onNavigate(entry.path);
        }}
      >
        <button
          type="button"
          className="twisty"
          aria-label={open ? "Replier" : "Déplier"}
          aria-expanded={open}
          onClick={(e) => {
            e.stopPropagation();
            void toggle();
          }}
        >
          <ChevronRight size={14} />
        </button>
        <FolderIcon size={16} />
        <span className="tree-name">{entry.name}</span>
      </div>
      {open && children && children.length > 0 && (
        <ul>
          {children.map((c) => (
            <TreeNode
              key={c.path}
              entry={c}
              depth={depth + 1}
              current={current}
              session={session}
              onNavigate={onNavigate}
            />
          ))}
        </ul>
      )}
    </li>
  );
}

type TreeProps = {
  current: string;
  session: string | null;
  onNavigate: (path: string) => void;
};

export function TreeView({ current, session, onNavigate }: TreeProps) {
  const [roots, setRoots] = useState<FileEntry[]>([]);

  useEffect(() => {
    api
      .listDir("", session)
      .then((list) => setRoots(list.filter((e) => e.isDir && !e.hidden)))
      .catch(() => setRoots([]));
  }, [session]);

  return (
    <ul className="tree">
      {roots.map((e) => (
        <TreeNode key={e.path} entry={e} depth={0} current={current} session={session} onNavigate={onNavigate} />
      ))}
    </ul>
  );
}
