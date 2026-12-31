import { useEffect, useState } from "react";
import { BundleType, getBundleType, getVersion } from "@tauri-apps/api/app";
import { Channel, invoke } from "@tauri-apps/api/core";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";

type UpdateEvent =
  | { event: "Started"; data: { contentLength?: number } }
  | { event: "Progress"; data: { chunkLength: number } }
  | { event: "Finished" };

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
    setStatus("Téléchargement…");
    let total = 0;
    let done = 0;
    const onEvent = (event: UpdateEvent) => {
      if (event.event === "Started") {
        total = event.data.contentLength ?? 0;
      } else if (event.event === "Progress") {
        done += event.data.chunkLength;
        setStatus(total > 0 ? `Téléchargement : ${Math.round((done / total) * 100)} %` : "Téléchargement…");
      } else {
        setStatus("Installation…");
      }
    };
    try {
      let bundleType: BundleType | null = null;
      try {
        bundleType = await getBundleType();
      } catch {
        bundleType = null;
      }
      if (bundleType === BundleType.Rpm) {
        // Sur Fedora/RPM 6, `rpm -U` refuse les paquets sans signature GPG :
        // on passe par notre commande qui ajoute `--nosignature` (la signature
        // minisign du paquet est vérifiée avant l'installation).
        const channel = new Channel<UpdateEvent>();
        channel.onmessage = onEvent;
        await invoke("install_rpm_update", { onEvent: channel });
      } else {
        await update.downloadAndInstall(onEvent);
      }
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
