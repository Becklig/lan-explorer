import { useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import type { FileEntry } from "../../types";
import { Modal } from "../common/Modal";
import { FolderIcon } from "../icons";

type Props = {
  /** Dossier actuellement accessible (vide = tout le disque partagé). */
  start: string;
  onChoose: (scope: string) => void;
  onCancel: () => void;
};

/** Choix du dossier accessible à un invité, dans le dossier partagé. */
export function ScopePicker({ start, onChoose, onCancel }: Props) {
  const [path, setPath] = useState(start);
  const [dirs, setDirs] = useState<FileEntry[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api
      .listDir(path, null)
      .then((list) => {
        setDirs(list.filter((e) => e.isDir && !e.hidden));
        setError(null);
      })
      .catch((e) => {
        setDirs([]);
        setError(String(e));
      });
  }, [path]);

  const parent = path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : "";

  return (
    <Modal
      title="Dossier accessible à l'invité"
      subtitle={path === "" ? "Tout le disque partagé" : path}
      width={560}
      onClose={onCancel}
      footer={
        <>
          <span className="grow" />
          <button type="button" className="btn primary" onClick={() => onChoose(path)}>
            {path === "" ? "Donner accès à tout le disque" : "Limiter l'accès à ce dossier"}
          </button>
          <button type="button" className="btn" onClick={onCancel}>
            Annuler
          </button>
        </>
      }
    >
      {path !== "" && (
        <button type="button" className="btn" onClick={() => setPath(parent)}>
          ↑ Dossier parent
        </button>
      )}
      <ul className="folder-list">
        {dirs.length === 0 && <li className="muted">Aucun sous-dossier.</li>}
        {dirs.map((d) => (
          <li key={d.path}>
            <button type="button" className="folder-row" onClick={() => setPath(d.path)}>
              <FolderIcon size={20} /> {d.name}
            </button>
          </li>
        ))}
      </ul>
      {error && <p className="error-text">{error}</p>}
    </Modal>
  );
}
