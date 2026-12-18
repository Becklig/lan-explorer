import { useState } from "react";
import { api } from "../../lib/tauri";
import type { InvitationInfo } from "../../types";
import { Modal } from "../common/Modal";

type Props = { currentPath: string; onClose: () => void };

export function InviteDialog({ currentPath, onClose }: Props) {
  const [scopeMode, setScopeMode] = useState<"all" | "folder">("all");
  const [write, setWrite] = useState(false);
  const [deleteMode, setDeleteMode] = useState("ask");
  const [remember, setRemember] = useState(true);
  const [invite, setInvite] = useState<InvitationInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  const create = async () => {
    try {
      const info = await api.createInvitation(
        scopeMode === "folder" ? currentPath : "",
        write,
        remember,
        deleteMode,
      );
      setInvite(info);
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  };

  const cancel = async () => {
    await api.cancelInvitation().catch(() => undefined);
    onClose();
  };

  if (invite) {
    const pinText = `${invite.pin.slice(0, 3)} ${invite.pin.slice(3)}`;
    return (
      <Modal
        title="Invitation prête"
        subtitle="À communiquer à la personne invitée"
        width={480}
        onClose={onClose}
        footer={
          <>
            <button type="button" className="btn" onClick={() => void cancel()}>
              Annuler l'invitation
            </button>
            <span className="grow" />
            <button type="button" className="btn primary" onClick={onClose}>
              Terminer
            </button>
          </>
        }
      >
        <p className="pin-display">{pinText}</p>
        <p className="center muted">Adresse de ce PC : {invite.address}</p>
        {invite.qrSvg && <div className="qr" dangerouslySetInnerHTML={{ __html: invite.qrSvg }} />}
        <p className="muted center">
          Valable {Math.round(invite.expiresInSecs / 60)} minutes, utilisable une seule fois.
          {remember ? " L'appareil sera mémorisé (reconnexion sans PIN)." : ""}
        </p>
      </Modal>
    );
  }

  return (
    <Modal
      title="Inviter un participant"
      subtitle="Par code PIN ou QR code"
      width={540}
      onClose={onClose}
      footer={
        <>
          <span className="grow" />
          <button type="button" className="btn primary" onClick={() => void create()}>
            Créer l'invitation
          </button>
          <button type="button" className="btn" onClick={onClose}>
            Annuler
          </button>
        </>
      }
    >
      <fieldset className="options">
        <legend>Dossiers accessibles</legend>
        <label className="check">
          <input type="radio" name="scope" checked={scopeMode === "all"} onChange={() => setScopeMode("all")} />
          Tout le disque hôte
        </label>
        <label className="check">
          <input
            type="radio"
            name="scope"
            disabled={currentPath === ""}
            checked={scopeMode === "folder"}
            onChange={() => setScopeMode("folder")}
          />
          Seulement ce dossier : {currentPath || "(ouvrez d'abord un sous-dossier)"}
        </label>
      </fieldset>
      <fieldset className="options">
        <legend>Droits</legend>
        <label className="check">
          <input type="radio" name="rights" checked={!write} onChange={() => setWrite(false)} />
          Lecture seule
        </label>
        <label className="check">
          <input type="radio" name="rights" checked={write} onChange={() => setWrite(true)} />
          Lecture et écriture (modifier, ajouter des fichiers et des dossiers)
        </label>
      </fieldset>
      {write && (
        <fieldset className="options">
          <legend>Suppression de fichiers et dossiers</legend>
          <label className="check">
            <input type="radio" name="del" checked={deleteMode === "ask"} onChange={() => setDeleteMode("ask")} />
            Avec ma confirmation à chaque fois (recommandé)
          </label>
          <label className="check">
            <input type="radio" name="del" checked={deleteMode === "deny"} onChange={() => setDeleteMode("deny")} />
            Interdite
          </label>
          <label className="check">
            <input type="radio" name="del" checked={deleteMode === "allow"} onChange={() => setDeleteMode("allow")} />
            Libre (sans me demander ; l'élément va quand même dans la corbeille)
          </label>
        </fieldset>
      )}
      <fieldset className="options">
        <legend>Reconnexion</legend>
        <label className="check">
          <input type="checkbox" checked={remember} onChange={(e) => setRemember(e.target.checked)} />
          Mémoriser cet appareil (reconnexion sans nouveau PIN, droits modifiables dans « Invités »)
        </label>
      </fieldset>
      {error && <p className="error-text">{error}</p>}
    </Modal>
  );
}
