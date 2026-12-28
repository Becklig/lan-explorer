import { useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import type { SettingsInfo } from "../../types";
import { Modal } from "../common/Modal";
import { FolderPicker } from "./FolderPicker";
import { SharedDrives } from "./SharedDrives";
import { UpdateSection } from "./UpdateSection";

export function SettingsDialog({ onClose }: { onClose: () => void }) {
  const [info, setInfo] = useState<SettingsInfo | null>(null);
  const [root, setRoot] = useState("");
  const [name, setName] = useState("");
  const [picking, setPicking] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    api
      .getSettings()
      .then((i) => {
        setInfo(i);
        setRoot(i.savedRoot ?? i.root);
        setName(i.savedHostName ?? i.hostName);
      })
      .catch((e) => setError(String(e)));
  }, []);

  const save = async () => {
    try {
      const updated = await api.saveSettings(root, name);
      setInfo(updated);
      setSaved(true);
      setError(null);
    } catch (e) {
      setError(String(e));
      setSaved(false);
    }
  };

  if (picking) {
    return (
      <FolderPicker
        start={root}
        onChoose={(path) => {
          setRoot(path);
          setSaved(false);
          setPicking(false);
        }}
        onCancel={() => setPicking(false)}
      />
    );
  }

  return (
    <Modal
      title="Réglages"
      subtitle="Pris en compte au prochain lancement de l'application"
      width={600}
      onClose={onClose}
      footer={
        <>
          <span className="grow" />
          <button type="button" className="btn primary" onClick={() => void save()}>
            Enregistrer
          </button>
          <button type="button" className="btn" onClick={onClose}>
            Fermer
          </button>
        </>
      }
    >
      <fieldset className="options">
        <legend>Dossier partagé</legend>
        <p className="path-text">{root}</p>
        <div className="vault-row">
          <button type="button" className="btn" onClick={() => setPicking(true)}>
            Choisir un dossier…
          </button>
          {info && (
            <button type="button" className="btn" onClick={() => setRoot(info.defaultRoot)}>
              Revenir au dossier personnel
            </button>
          )}
        </div>
        <p className="muted">
          C'est ce que verront vos invités avec l'accès « Tout le disque hôte », et ce qu'affiche « Disque
          Hôte ». Conseil : partagez un dossier dédié plutôt que votre dossier personnel. Les fichiers
          cachés ne sont jamais accessibles aux invités.
        </p>
      </fieldset>

      <SharedDrives />
      <UpdateSection />

      <fieldset className="options">
        <legend>Nom de cet ordinateur</legend>
        <input
          className="manual-address"
          value={name}
          maxLength={40}
          onChange={(e) => {
            setName(e.target.value);
            setSaved(false);
          }}
          aria-label="Nom de cet ordinateur"
        />
        <p className="muted">Affiché aux autres ordinateurs du réseau et dans leurs listes.</p>
      </fieldset>

      {info && (
        <p className="muted">
          Données de l'application : {info.dataDir}
          <br />
          Port réseau : {info.port || "—"}
        </p>
      )}
      {saved && info && info.restartNeeded && (
        <p className="notice-ok">Réglages enregistrés. Fermez puis relancez l'application pour les appliquer.</p>
      )}
      {saved && info && !info.restartNeeded && <p className="notice-ok">Réglages enregistrés.</p>}
      {error && <p className="error-text">{error}</p>}
    </Modal>
  );
}
