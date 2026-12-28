import { useEffect, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";

export function UpdateSection() {
  const [version, setVersion] = useState("");
  const [update, setUpdate] = useState<Update | null>(null);
  const [status, setStatus] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    getVersion().then(setVersion).catch(() => setVersion("?"));
  }, []);

  const search = async () => {
    setBusy(true);
    setUpdate(null);
    setStatus("Recherche…");
    try {
      const found = await check();
      setUpdate(found);
      setStatus(found ? `La version ${found.version} est disponible.` : "Le logiciel est à jour.");
    } catch (e) {
      setStatus(`Vérification impossible (pas d'Internet ou aucune version publiée) : ${String(e)}`);
    } finally {
      setBusy(false);
    }
  };

  const install = async () => {
    if (!update) return;
    setBusy(true);
    let total = 0;
    let done = 0;
    try {
      await update.downloadAndInstall((event) => {
        if (event.event === "Started") {
          total = event.data.contentLength ?? 0;
        } else if (event.event === "Progress") {
          done += event.data.chunkLength;
          setStatus(total > 0 ? `Téléchargement : ${Math.round((done / total) * 100)} %` : "Téléchargement…");
        } else {
          setStatus("Installation…");
        }
      });
      await relaunch();
    } catch (e) {
      setStatus(`La mise à jour a échoué : ${String(e)}`);
      setBusy(false);
    }
  };

  return (
    <fieldset className="options">
      <legend>Mise à jour</legend>
      <p>Version installée : <strong>{version}</strong></p>
      {update ? (
        <button type="button" className="btn primary" disabled={busy} onClick={() => void install()}>
          Installer la version {update.version} et redémarrer
        </button>
      ) : (
        <button type="button" className="btn primary" disabled={busy} onClick={() => void search()}>
          Mise à jour
        </button>
      )}
      {status && <p className="muted">{status}</p>}
    </fieldset>
  );
}
