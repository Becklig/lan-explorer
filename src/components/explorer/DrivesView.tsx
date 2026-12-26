import { formatSize } from "../../lib/format";
import type { Place } from "../../types";
import { DriveIcon } from "../icons";
import { PlaceIcon } from "../PlaceIcon";

type Props = {
  places: Place[];
  isRemote: boolean;
  onOpen: (path: string) => void;
};

/** Page « Ce PC » : dossiers principaux et disques. */
export function DrivesView({ places, isRemote, onOpen }: Props) {
  const folders = places.filter((p) => p.kind === "folder");
  const drives = places.filter((p) => p.kind === "drive");

  return (
    <div className="thispc">
      {folders.length > 0 && (
        <>
          <p className="list-title">Dossiers</p>
          <div className="place-grid">
            {folders.map((f) => (
              <button key={f.id} type="button" className="cell" onClick={() => onOpen(f.path)}>
                <PlaceIcon id={f.id} size={48} />
                <span className="cell-name">{f.name}</span>
              </button>
            ))}
          </div>
        </>
      )}

      <p className="list-title">Périphériques et lecteurs</p>
      {drives.length === 0 && (
        <p className="muted">
          {isRemote ? "L'hôte ne partage aucun disque avec vous." : "Aucun disque détecté."}
        </p>
      )}
      <div className="drive-grid">
        {drives.map((d) => {
          const total = d.total ?? 0;
          const free = d.free ?? 0;
          const used = total > 0 ? Math.round(((total - free) / total) * 100) : 0;
          return (
            <button key={d.id} type="button" className="drive-card" onClick={() => onOpen(d.path)}>
              <DriveIcon size={40} />
              <span className="drive-info">
                <strong>{d.name}</strong>
                <span className="drive-bar">
                  <span className={used >= 90 ? "full" : ""} style={{ width: `${used}%` }} />
                </span>
                <small className="muted">
                  {formatSize(free)} libres sur {formatSize(total)}
                  {!isRemote && d.shared ? " · partagé" : ""}
                </small>
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}
