export function Breadcrumb({ path, onNavigate }: { path: string; onNavigate: (p: string) => void }) {
  const parts = path ? path.split("/") : [];
  return (
    <nav className="crumbs" aria-label="Chemin">
      <button type="button" onClick={() => onNavigate("")}>
        Disque Hôte
      </button>
      {parts.map((part, i) => {
        const target = parts.slice(0, i + 1).join("/");
        return (
          <span key={target} className="crumb">
            <span className="sep" aria-hidden="true">›</span>
            <button type="button" onClick={() => onNavigate(target)}>
              {part}
            </button>
          </span>
        );
      })}
    </nav>
  );
}
