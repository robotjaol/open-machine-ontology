import { useEffect, useState } from "react";
import { TokenForm } from "@/components/token-form";
import { ToastProvider } from "@/components/ui/toast";
import { AppShell } from "@/components/shell";
import { Activity, Cable, Database, Gauge, LayoutDashboard, Network, Share2 } from "lucide-react";
import { api, getToken, setDeniedHandler, setToken } from "@/lib/api";
import { applyTheme, loadTheme } from "@/lib/theme";
import { GraphPage } from "@/pages/graph";
import { InsightsPage } from "@/pages/insights";
import { LivePage } from "@/pages/live";
import { MappingPage } from "@/pages/mapping";
import { OverviewPage } from "@/pages/overview";
import { RegistryPage } from "@/pages/registry";
import { SourcesPage } from "@/pages/sources";

const PAGES = [
  { id: "overview", label: "Overview", icon: LayoutDashboard },
  { id: "insights", label: "Insights", icon: Activity },
  { id: "sources", label: "Sources", icon: Cable },
  { id: "mapping", label: "Tag mapping", icon: Share2 },
  { id: "registry", label: "Registry", icon: Database },
  { id: "graph", label: "Graph", icon: Network },
  { id: "live", label: "Live values", icon: Gauge },
];

type Role = "writer" | "reader" | "open";

// hash keeps page on reload
function readHash(): string {
  const id = window.location.hash.replace("#", "");
  return PAGES.some((page) => page.id === id) ? id : "overview";
}

export function App() {
  const [role, setRole] = useState<Role | null>(null);
  const [needToken, setNeedToken] = useState(false);
  const [message, setMessage] = useState("");
  const [page, setPage] = useState(readHash());
  const [theme, setTheme] = useState(loadTheme());

  useEffect(() => applyTheme(theme), [theme]);
  useEffect(() => {
    const onHash = () => setPage(readHash());
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  }, []);

  // any 401 shows the form
  useEffect(() => {
    setDeniedHandler(() => {
      setToken("");
      setRole(null);
      setNeedToken(true);
    });
  }, []);

  async function connect() {
    try {
      const me = await api<{ role: Role }>("/v1/me");
      setRole(me.role);
      setNeedToken(false);
      setMessage("");
    } catch (problem) {
      const text = problem instanceof Error ? problem.message : "";
      if (!text.includes("token needed")) setMessage("Cannot reach the server");
    }
  }

  useEffect(() => {
    connect();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function logout() {
    setToken("");
    setRole(null);
    setNeedToken(true);
  }

  if (needToken) {
    return (
      <TokenForm
        message={message}
        onDone={async (value) => {
          setToken(value);
          setMessage("Token was not accepted");
          await connect();
        }}
      />
    );
  }
  if (!role) {
    return <p className="p-6 text-sm text-muted">{message || "Connecting"}</p>;
  }

  const canEdit = role !== "reader";
  return (
    <ToastProvider>
      <AppShell
        brand="FORTA Ontology"
        items={PAGES}
        current={page}
        user={null}
        theme={theme}
        onTheme={() => setTheme(theme === "dark" ? "light" : "dark")}
        onLogout={getToken() ? logout : undefined}
        footer={"Access: " + (role === "open" ? "open (no token)" : role === "writer" ? "read and write" : "read only")}
      >
        {page === "overview" && <OverviewPage />}
        {page === "insights" && <InsightsPage />}
        {page === "sources" && <SourcesPage canEdit={canEdit} />}
        {page === "mapping" && <MappingPage canEdit={canEdit} />}
        {page === "registry" && <RegistryPage canEdit={canEdit} />}
        {page === "graph" && <GraphPage />}
        {page === "live" && <LivePage />}
      </AppShell>
    </ToastProvider>
  );
}
