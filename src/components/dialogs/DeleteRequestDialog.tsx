import type { PendingDelete } from "../../types";
import { Modal } from "../common/Modal";

type Props = {
  request: PendingDelete;
  onAnswer: (id: string, allow: boolean) => void;
};

/** Fenêtre affichée à l'hôte quand un invité demande à supprimer un élément. */
export function DeleteRequestDialog({ request, onAnswer }: Props) {
  return (
    <Modal
      title="Demande de suppression"
      width={500}
      onClose={() => onAnswer(request.id, false)}
      footer={
        <>
          <span className="grow" />
          <button type="button" className="btn primary" onClick={() => onAnswer(request.id, true)}>
            Autoriser
          </button>
          <button type="button" className="btn" onClick={() => onAnswer(request.id, false)}>
            Refuser
          </button>
        </>
      }
    >
      <p>
        <strong>{request.guest}</strong> demande à supprimer {request.isDir ? "le dossier" : "le fichier"} :
      </p>
      <p className="path-text">{request.path}</p>
      <p className="muted">
        S'il est autorisé, l'élément est déplacé dans la corbeille de cet ordinateur (récupérable depuis
        « Invités » → « Ouvrir la corbeille »). Sans réponse sous 40 secondes, la demande est refusée.
      </p>
    </Modal>
  );
}
