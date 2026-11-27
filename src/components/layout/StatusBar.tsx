export function StatusBar({ count, notice }: { count: number; notice: string | null }) {
  return (
    <footer className="statusbar" role="status">
      <span>
        {count} élément{count > 1 ? "s" : ""}
      </span>
      {notice && <span className="notice">{notice}</span>}
    </footer>
  );
}
