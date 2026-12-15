import { useCallback, useEffect, useRef, useState } from "react";
import { api } from "../../lib/tauri";
import { decodeQrFromFile, parseInvitationLink } from "../../lib/qr";
import type { KnownInfo, RemoteSummary, SessionInfo } from "../../types";
import { Modal } from "../common/Modal";
import { CameraIcon, MonitorIcon } from "../icons";
import { QrScanner } from "./QrScanner";

type Props = {
  onClose: () => void;
  onJoined: (session: RemoteSummary) => void;
  onOpenSession: (id: string) => void;
};

export function JoinSessionDialog({ onClose, onJoined, onOpenSession }: Props) {
  const [pin, setPin] = useState("");
  const [sessions, setSessions] = useState<SessionInfo[]>([]);
  const [known, setKnown] = useState<KnownInfo[]>([]);
  const [picked, setPicked] = useState<string | null>(null);
  const [manual, setManual] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [scanning, setScanning] = useState(false);
  const fileRef = useRef<HTMLInputElement>(null);

  const refresh = useCallback(() => {
    api.discoverSessions().then(setSessions).catch(() => setSessions([]));
    api.listKnown().then(setKnown).catch(() => setKnown([]));
  }, []);

  useEffect(() => {
    refresh();
    const id = window.setInterval(refresh, 2000);
    return () => window.clearInterval(id);
  }, [refresh]);

  const onPin = (value: string) => {
    const digits = value.replace(/\D/g, "").slice(0, 6);
    setPin(digits.length > 3 ? `${digits.slice(0, 3)} ${digits.slice(3)}` : digits);
  };

  const run = async (action: () => Promise<RemoteSummary>) => {
    setBusy(true);
    setError(null);
    try {
      onJoined(await action());
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const address = manual.trim() !== "" ? manual.trim() : (picked ?? "");
  const digits = pin.replace(/\s/g, "");

  /** Lien d'invitation (QR code ou texte collé) : connexion immédiate. */
  const handleLink = (text: string): boolean => {
    const parsed = parseInvitationLink(text);
    if (!parsed) return false;
    void run(() => api.joinSession(parsed.address, parsed.pin));
    return true;
  };

  const onImage = (file: File | undefined) => {
    if (!file) return;
    decodeQrFromFile(file)
      .then((text) => {
        if (!text) setError("Aucun QR code lisible dans cette image.");
        else if (!handleLink(text)) setError("Ce QR code n'est pas une invitation LAN Explorer.");
      })
      .catch(() => setError("Image illisible."));
  };

  const onManual = (value: string) => {
    const parsed = parseInvitationLink(value);
    if (parsed) {
      setManual(parsed.address);
      onPin(parsed.pin);
    } else {
      setManual(value);
    }
  };

  const count = sessions.length + known.filter((k) => k.online).length;

  return (
    <Modal
      title="Rejoindre une session LAN"
      subtitle="Code d'invitation ou QR code"
      width={600}
      onClose={onClose}
      footer={
        <>
          <span className="muted grow">
            {count} session{count > 1 ? "s" : ""} active{count > 1 ? "s" : ""} sur le réseau local.
          </span>
          <button
            type="button"
            className="btn primary"
            disabled={busy || digits.length !== 6 || address === ""}
            onClick={() => void run(() => api.joinSession(address, digits))}
          >
            Rejoindre
          </button>
          <button type="button" className="btn" onClick={onClose}>
            Annuler
          </button>
        </>
      }
    >
      <input
        className="pin-input"
        inputMode="numeric"
        placeholder="Code PIN à 6 chiffres (ex. 347 892)"
        value={pin}
        onChange={(e) => onPin(e.target.value)}
        aria-label="Code PIN à 6 chiffres"
        autoFocus
      />

      <div className="center gap">
        <button
          type="button"
          className="btn"
          onClick={() => {
            setError(null);
            setScanning((s) => !s);
          }}
        >
          <CameraIcon size={15} /> {scanning ? "Arrêter le scan" : "Scanner le QR code"}
        </button>
        <button type="button" className="btn" onClick={() => fileRef.current?.click()}>
          Importer une image
        </button>
        <input
          ref={fileRef}
          type="file"
          accept="image/*"
          hidden
          onChange={(e) => {
            onImage(e.target.files?.[0]);
            e.target.value = "";
          }}
        />
      </div>

      {scanning && (
        <QrScanner
          onResult={(text) => {
            setScanning(false);
            if (!handleLink(text)) setError("Ce QR code n'est pas une invitation LAN Explorer.");
          }}
          onError={(message) => {
            setScanning(false);
            setError(message);
          }}
        />
      )}

      {known.length > 0 && (
        <>
          <p className="list-title">Appareils mémorisés (sans PIN)</p>
          <ul className="session-list">
            {known.map((k) => (
              <li key={k.hostId} className="session-row">
                <button
                  type="button"
                  className="session-btn"
                  disabled={busy}
                  onClick={() =>
                    k.connectedId ? onOpenSession(k.connectedId) : void run(() => api.connectKnown(k.hostId, k.address))
                  }
                >
                  <MonitorIcon />
                  <span className="session-text">
                    <strong>{k.hostName}</strong>
                    <small>{k.online ? `(en ligne, ${k.address})` : `(hors ligne ou injoignable, ${k.address})`}</small>
                  </span>
                  <span>{k.connectedId ? "Connecté" : "Se reconnecter"}</span>
                </button>
                <button
                  type="button"
                  className="session-leave"
                  aria-label={`Oublier ${k.hostName}`}
                  title="Oublier cet hôte"
                  onClick={() => {
                    void api.forgetHost(k.hostId).then(refresh);
                  }}
                >
                  ×
                </button>
              </li>
            ))}
          </ul>
        </>
      )}

      <p className="list-title">Autres sessions détectées</p>
      <ul className="session-list">
        {sessions.length === 0 && (
          <li className="muted">Aucune session détectée. Vous pouvez saisir son adresse ci-dessous.</li>
        )}
        {sessions.map((s) => (
          <li key={s.id} className={"session-row" + (picked === s.address ? " picked" : "")}>
            <button
              type="button"
              className="session-btn"
              onClick={() => (s.sessionId ? onOpenSession(s.sessionId) : setPicked(s.address))}
            >
              <MonitorIcon />
              <span className="session-text">
                <strong>{s.name}</strong>
                <small>(en ligne, {s.address})</small>
              </span>
              <span>{s.state === "connected" ? "Connecté" : "Demander l'accès"}</span>
            </button>
          </li>
        ))}
      </ul>

      <input
        className="manual-address"
        placeholder="Adresse de l'hôte (ex. 192.168.1.10:47474) ou lien d'invitation collé"
        value={manual}
        onChange={(e) => onManual(e.target.value)}
        aria-label="Adresse de l'hôte"
      />
      {error && <p className="error-text">{error}</p>}
    </Modal>
  );
}
