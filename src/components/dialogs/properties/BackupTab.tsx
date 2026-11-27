export function BackupTab() {
  return (
    <div>
      <dl className="props">
        <dt>Statut :</dt>
        <dd>Non sauvegardé</dd>
        <dt>Dernier snapshot :</dt>
        <dd>—</dd>
        <dt>Versions :</dt>
        <dd>—</dd>
      </dl>
      <p className="muted">
        Les backups « Parachute » et « Coffre-fort », avec restauration de versions, arrivent en phase 3.
      </p>
    </div>
  );
}
