import { ListRow, type ViewProps } from "./FileItem";

export function FileList({ entries, selected, onSelect, onOpen, onMenu }: ViewProps) {
  return (
    <table className="list">
      <thead>
        <tr>
          <th>Nom</th>
          <th>Modifié</th>
          <th className="num">Taille</th>
          <th>Type</th>
        </tr>
      </thead>
      <tbody>
        {entries.map((entry) => (
          <ListRow
            key={entry.path}
            entry={entry}
            selected={selected === entry.path}
            onSelect={() => onSelect(entry.path)}
            onOpen={() => onOpen(entry)}
            onMenu={(x, y) => onMenu(entry, x, y)}
          />
        ))}
      </tbody>
    </table>
  );
}
