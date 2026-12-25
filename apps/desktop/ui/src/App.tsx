export function App() {
  const base = `${window.location.protocol}//${window.location.hostname || 'localhost'}:8787`;
  return (
    <main className="desktop-shell">
      <section className="desktop-card">
        <p className="eyebrow">9BIZ.AI · Desktop app</p>
        <h1>Owner dashboard</h1>
        <p>
          This desktop app is a shell that opens the dashboard served by the local server. Business
          data lives in the data directory of the <code>9bizd</code> process, not in the WebView.
        </p>
        <ol>
          <li>Run <code>npm run dev</code> or <code>9bizd demo</code> on the server machine.</li>
          <li>Open <code>{base}/</code> in a browser on the same machine.</li>
          <li>Sign in with the Owner account created when the Workspace was initialized.</li>
        </ol>
        <p className="note">
          This build does not yet package an IPC named pipe, a Windows service, or the Tunnel. See
          <code>docs/architecture/9biz-source-architecture.vi.md</code> for what exists in the source
          and what is still a design boundary.
        </p>
        <a className="link-button" href={`${base}/`}>Open dashboard</a>
      </section>
    </main>
  );
}
