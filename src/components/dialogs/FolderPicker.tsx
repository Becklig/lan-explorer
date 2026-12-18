import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import type { FolderListing } from "../../types";
import { Modal } from "../common/Modal";
import { FileIcon, FolderIcon } from "../icons";

type Props = {
  start: string;
  /** « folder » : choisir un dossier ; « file » : choisir un fichier à envoyer. */
  mode?: "folder" | "file";
  onChoose: (path: string) => void;
  onCancel: () => void;
};

export function FolderPicker({ start, mode = "folder", onChoose, onCancel }: Props) {
  const [listing, setListing] = useState<FolderListing | null>(null);
  const [error, setError] = useState<string | null>(null);

  const open = useCallback(
    (path: string | null) => {
      api
        .browseFolders(path, mode === "file")
        .then((l) => {
          setListing(l);
          setError(null);
        })
        .catch((e) => setError(String(e)));
    },
    [mode],
  );

  useEffect(() => {
    open(start === "" ? null : start);
  }, [open, start]);

  const parent = listing ? listing.parent : null;

  return (
    <Modal
      title={mode === "file" ? "Choisir un fichier à envoyer" : "Choisir un dossier"}
      subtitle={listing ? listing.path : ""}
      width={560}
      onClose={onCancel}
      footer={
        <>
          <span className="grow" />
          {mode === "folder" && (
            <button
              type="button"
              className="btn primary"
              disabled={!listing}
              onClick={() => listing && onChoose(listing.path)}
            >
              Choisir ce dossier
            </button>
          )}
          <button type="button" className="btn" onClick={onCancel}>
            Annuler
          </button>
        </>
      }
    >
      {parent !== null && (
        <button type="button" className="btn" onClick={() => open(parent)}>
          ↑ Dossier parent
        </button>
      )}
      <ul className="folder-list">
        {listing && listing.dirs.length === 0 && (mode === "folder" || listing.files.length === 0) && (
          <li className="muted">{mode === "folder" ? "Aucun sous-dossier." : "Dossier vide."}</li>
        )}
        {listing &&
          listing.dirs.map((d) => (
            <li key={d.path}>
              <button type="button" className="folder-row" onClick={() => open(d.path)}>
                <FolderIcon size={20} /> {d.name}
              </button>
            </li>
          ))}
        {listing &&
          mode === "file" &&
          listing.files.map((f) => (
            <li key={f.path}>
              <button type="button" className="folder-row" onClick={() => onChoose(f.path)}>
                <FileIcon name={f.name} size={20} /> {f.name}
              </button>
            </li>
          ))}
      </ul>
      {error && <p className="error-text">{error}</p>}
    </Modal>
  );
}
