import { useCallback, useEffect, useState } from "react";
import { api } from "../../lib/tauri";
import { formatSize } from "../../lib/format";
import type { Place } from "../../types";

/** Réglage : quels disques les invités peuvent voir. */
export function SharedDrives() {
  const [drives, setDrives] = useState<Place[]>([]);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(() => {
    api
      .listPlaces(null)
      .then((list) => setDrives(list.filter((p) => p.kind === "drive")))
      .catch((e) => setError(String(e)));
  }, []);

  useEffect(() => {
    load();
  }, [load]);

  const toggle = (id: string, shared: boolean) => {
    setError(null);
    api
      .setDriveShared(id, shared)
      .then(load)
      .catch((e) => setError(String(e)));
  };

  return (
    <fieldset className="options">
      <legend>Disques partagés avec les invités</legend>
      <p className="muted">
        Les disques cochés sont visibles par les invités ayant accès à « Tout le disque hôte », avec leurs droits.
        Effet immédiat. Ne partagez que ce qui est nécessaire.
      </p>
      {drives.map((d) => (
        <label key={d.id} className="check">
          <input type="checkbox" checked={d.shared} onChange={(e) => toggle(d.id, e.target.checked)} />
          {d.name} ({formatSize(d.free ?? 0)} libres)
        </label>
      ))}
      {error && <p className="error-text">{error}</p>}
    </fieldset>
  );
}
