import type { FileEntry } from "../../types";
import { formatDateShort, formatSize, kindLabel } from "../../lib/format";
import { FileIcon, FolderIcon, LockIcon } from "../icons";

export type ViewProps = {
  entries: FileEntry[];
  selected: string | null;
  onSelect: (path: string) => void;
  onOpen: (entry: FileEntry) => void;
  onMenu: (entry: FileEntry, x: number, y: number) => void;
};

type ItemProps = {
  entry: FileEntry;
  selected: boolean;
  onSelect: () => void;
  onOpen: () => void;
  onMenu: (x: number, y: number) => void;
};

const lockTitle = (entry: FileEntry) =>
  entry.lockedBy ? `${entry.name} (verrouillé par ${entry.lockedBy})` : entry.name;

export function GridItem({ entry, selected, onSelect, onOpen, onMenu }: ItemProps) {
  return (
    <button
      type="button"
      className={"cell" + (selected ? " selected" : "")}
      title={lockTitle(entry)}
      onClick={(e) => {
        e.stopPropagation();
        onSelect();
      }}
      onDoubleClick={onOpen}
      onContextMenu={(e) => {
        e.preventDefault();
        e.stopPropagation();
        onSelect();
        onMenu(e.clientX, e.clientY);
      }}
    >
      <span className="cell-icon">
        {entry.isDir ? <FolderIcon size={64} /> : <FileIcon name={entry.name} size={56} />}
        {entry.lockedBy && (
          <span className="lock-badge">
            <LockIcon size={12} />
          </span>
        )}
      </span>
      <span className="cell-name">{entry.name}</span>
    </button>
  );
}

export function ListRow({ entry, selected, onSelect, onOpen, onMenu }: ItemProps) {
  return (
    <tr
      className={selected ? "selected" : ""}
      tabIndex={0}
      title={lockTitle(entry)}
      onClick={(e) => {
        e.stopPropagation();
        onSelect();
      }}
      onFocus={onSelect}
      onDoubleClick={onOpen}
      onContextMenu={(e) => {
        e.preventDefault();
        e.stopPropagation();
        onSelect();
        onMenu(e.clientX, e.clientY);
      }}
    >
      <td className="col-name">
        <span className="row-icon">
          {entry.isDir ? <FolderIcon size={22} /> : <FileIcon name={entry.name} size={22} />}
        </span>
        <span>{entry.name}</span>
        {entry.lockedBy && (
          <span className="lock-inline" title={`Verrouillé par ${entry.lockedBy}`}>
            <LockIcon size={13} />
          </span>
        )}
      </td>
      <td>{formatDateShort(entry.modified)}</td>
      <td className="num">{entry.isDir ? "—" : formatSize(entry.size)}</td>
      <td>{kindLabel(entry.kind)}</td>
    </tr>
  );
}
