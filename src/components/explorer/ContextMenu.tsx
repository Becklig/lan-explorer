import type { FileEntry } from "../../types";

export type MenuState = { x: number; y: number; entry: FileEntry | null };

type Props = {
  menu: MenuState;
  canWrite: boolean;
  isRemote: boolean;
  onClose: () => void;
  onOpen: (entry: FileEntry) => void;
  onEdit: (entry: FileEntry) => void;
  onSend: (entry: FileEntry) => void;
  onToggleLock: (entry: FileEntry) => void;
  onDelete: (entry: FileEntry) => void;
  onNewFolder: () => void;
  onNewFile: () => void;
  onUpload: () => void;
  onProperties: (path: string | null) => void;
  onRefresh: () => void;
};

export function ContextMenu({
  menu,
  canWrite,
  isRemote,
  onClose,
  onOpen,
  onEdit,
  onSend,
  onToggleLock,
  onDelete,
  onNewFolder,
  onNewFile,
  onUpload,
  onProperties,
  onRefresh,
}: Props) {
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
        left: Math.min(menu.x, window.innerWidth - 270),
        top: Math.min(menu.y, window.innerHeight - 300),
      }}
      onClick={(e) => e.stopPropagation()}
      onContextMenu={(e) => e.preventDefault()}
    >
      {entry && (
        <li>
          <button type="button" role="menuitem" onClick={run(() => onOpen(entry))}>
            Ouvrir
          </button>
        </li>
      )}
      {entry && !entry.isDir && canWrite && (
        <li>
          <button type="button" role="menuitem" onClick={run(() => onEdit(entry))}>
            Modifier (verrouiller et ouvrir)
          </button>
        </li>
      )}
      {entry && !entry.isDir && canWrite && isRemote && (
        <li>
          <button type="button" role="menuitem" onClick={run(() => onSend(entry))}>
            Envoyer mes modifications
          </button>
        </li>
      )}
      {entry && !entry.isDir && canWrite && (
        <li>
          <button type="button" role="menuitem" onClick={run(() => onToggleLock(entry))}>
            {entry.lockedBy ? "Déverrouiller" : "Verrouiller"}
          </button>
        </li>
      )}
      {entry && canWrite && (
        <li>
          <button type="button" role="menuitem" onClick={run(() => onDelete(entry))}>
            Supprimer…
          </button>
        </li>
      )}
      {!entry && canWrite && (
        <>
          <li>
            <button type="button" role="menuitem" onClick={run(onNewFolder)}>
              Nouveau dossier…
            </button>
          </li>
          <li>
            <button type="button" role="menuitem" onClick={run(onNewFile)}>
              Nouveau fichier…
            </button>
          </li>
          {isRemote && (
            <li>
              <button type="button" role="menuitem" onClick={run(onUpload)}>
                Envoyer un fichier…
              </button>
            </li>
          )}
        </>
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
