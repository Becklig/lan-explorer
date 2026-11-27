import { Modal } from "../common/Modal";

export function InviteDialog({ onClose }: { onClose: () => void }) {
  return (
    <Modal
      title="Inviter un participant"
      subtitle="Par code PIN ou QR code"
      width={480}
      onClose={onClose}
      footer={
        <>
          <span className="grow" />
          <button type="button" className="btn primary" onClick={onClose}>
            Fermer
          </button>
        </>
      }
    >
      <p>
        La génération de l'invitation et le choix des permissions (lecture seule ou lecture/écriture sur des
        dossiers précis) arrivent avec le moteur réseau, en phase 2.
      </p>
    </Modal>
  );
}
