import { formatSize } from "../../lib/format";
import type { TransferProgress } from "../../types";

type Props = {
  count: number;
  notice: string | null;
  transfer: TransferProgress | null;
};

export function StatusBar({ count, notice, transfer }: Props) {
  const percent = transfer && transfer.total > 0 ? Math.round((transfer.done / transfer.total) * 100) : 0;
  return (
    <footer className="statusbar" role="status">
      <span>
        {count} élément{count > 1 ? "s" : ""}
      </span>
      {transfer && (
        <span className="transfer">
          <progress value={transfer.done} max={Math.max(transfer.total, 1)} />
          {transfer.kind === "upload" ? "Envoi" : "Téléchargement"} de {transfer.name} : {percent} % (
          {formatSize(transfer.done)} / {formatSize(transfer.total)})
        </span>
      )}
      {notice && <span className="notice">{notice}</span>}
    </footer>
  );
}
