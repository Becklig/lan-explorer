import { GridItem, type ViewProps } from "./FileItem";

export function FileGrid({ entries, selected, onSelect, onOpen, onMenu }: ViewProps) {
  return (
    <div className="grid">
      {entries.map((entry) => (
        <GridItem
          key={entry.path}
          entry={entry}
          selected={selected === entry.path}
          onSelect={() => onSelect(entry.path)}
          onOpen={() => onOpen(entry)}
          onMenu={(x, y) => onMenu(entry, x, y)}
        />
      ))}
    </div>
  );
}
