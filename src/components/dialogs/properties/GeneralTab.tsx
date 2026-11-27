import type { Properties } from "../../../types";
import { formatDate, formatSizeExact, kindLabel } from "../../../lib/format";
import { FileIcon, FolderIcon } from "../../icons";

export function GeneralTab({ p }: { p: Properties }) {
  const parent = p.path.includes("/") ? p.path.slice(0, p.path.lastIndexOf("/")).split("/") : [];
  const location = p.path === "" ? "Racine du partage" : ["Disque Hôte", ...parent].join(" / ");

  return (
    <div>
      <div className="prop-icon">{p.isDir ? <FolderIcon size={48} /> : <FileIcon name={p.name} size={48} />}</div>
      <dl className="props">
        <dt>Nom :</dt>
        <dd>{p.name}</dd>
        <dt>Type :</dt>
        <dd>{kindLabel(p.kind)}</dd>
        <dt>Emplacement :</dt>
        <dd>{location}</dd>
        <dt>Taille :</dt>
        <dd>{p.isDir ? "—" : formatSizeExact(p.size)}</dd>
        <dt>Créé :</dt>
        <dd>{formatDate(p.created)}</dd>
        <dt>Modifié :</dt>
        <dd>{formatDate(p.modified)}</dd>
        <dt>Attributs :</dt>
        <dd>
          <label className="check">
            <input type="checkbox" checked={p.readonly} disabled readOnly /> Lecture seule
          </label>
          <label className="check">
            <input type="checkbox" checked={p.hidden} disabled readOnly /> Caché
          </label>
        </dd>
      </dl>
    </div>
  );
}
