import { useState } from "react";
import { Modal } from "../common/Modal";

type Props = {
  title: string;
  label: string;
  confirmLabel: string;
  onConfirm: (name: string) => void;
  onClose: () => void;
};

/** Demande un nom (nouveau dossier, nouveau fichier). */
export function NameDialog({ title, label, confirmLabel, onConfirm, onClose }: Props) {
  const [name, setName] = useState("");

  const submit = () => {
    const trimmed = name.trim();
    if (trimmed !== "") onConfirm(trimmed);
  };

  return (
    <Modal
      title={title}
      width={440}
      onClose={onClose}
      footer={
        <>
          <span className="grow" />
          <button type="button" className="btn primary" disabled={name.trim() === ""} onClick={submit}>
            {confirmLabel}
          </button>
          <button type="button" className="btn" onClick={onClose}>
            Annuler
          </button>
        </>
      }
    >
      <input
        className="manual-address"
        value={name}
        maxLength={120}
        autoFocus
        placeholder={label}
        aria-label={label}
        onChange={(e) => setName(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") submit();
        }}
      />
      <p className="muted">Le nom ne peut pas contenir « / » ni commencer par un point.</p>
    </Modal>
  );
}
