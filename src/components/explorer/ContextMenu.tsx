import type { FileEntry } from "../../types";

export type MenuState = { x: number; y: number; entry: FileEntry | null };

type Props = {
  menu: MenuState;
  canWrite: boolean;
  onClose: () => void;
  onOpen: (entry: FileEntry) => void;
  onToggleLock: (entry: FileEntry) => void;
  onProperties: (path: string | null) => void;
  onRefresh: () => void;
};

export function ContextMenu({ menu, canWrite, onClose, onOpen, onToggleLock, onProperties, onRefresh }: Props) {
  const { entry } = menu;
  const run = (fn: () => void) => () => {
    fn();
    onClose();
  };

  return (
    <ul
      className="menu"
      role="menu"
      style={{
        left: Math.min(menu.x, window.innerWidth - 230),
        top: Math.min(menu.y, window.innerHeight - 140),
      }}
      onClick={(e) => e.stopPropagation()}
      onContextMenu={(e) => e.preventDefault()}
    >
      {entry && entry.isDir && (
        <li>
          <button type="button" role="menuitem" onClick={run(() => onOpen(entry))}>
            Ouvrir
          </button>
        </li>
      )}
      {entry && !entry.isDir && canWrite && (
        <li>
          <button type="button" role="menuitem" onClick={run(() => onToggleLock(entry))}>
            {entry.lockedBy ? "Déverrouiller" : "Verrouiller pour édition"}
          </button>
        </li>
      )}
      {!entry && (
        <li>
          <button type="button" role="menuitem" onClick={run(onRefresh)}>
            Actualiser
          </button>
        </li>
      )}
      <li>
        <button type="button" role="menuitem" onClick={run(() => onProperties(entry ? entry.path : null))}>
          Propriétés
        </button>
      </li>
    </ul>
  );
}
