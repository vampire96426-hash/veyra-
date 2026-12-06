import { useEffect } from "react";
import { DashboardView } from "./windows/DashboardView";
import { OverlayView } from "./windows/OverlayView";

function detectWindowMode(): "overlay" | "dashboard" {
  const params = new URLSearchParams(window.location.search);
  return params.get("window") === "overlay" ? "overlay" : "dashboard";
}

export function App() {
  const mode = detectWindowMode();

  useEffect(() => {
    document.body.classList.remove("mode-overlay", "mode-dashboard");
    document.body.classList.add(mode === "overlay" ? "mode-overlay" : "mode-dashboard");
  }, [mode]);

  return mode === "overlay" ? <OverlayView /> : <DashboardView />;
}

export default App;
