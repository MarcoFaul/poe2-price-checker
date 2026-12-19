import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Dashboard } from "./dashboard/Dashboard";
import { Overlay } from "./overlay/Overlay";
import { I18nProvider } from "./i18n";
import { useSettings } from "./lib/hooks";
import "./styles.css";

// Both windows load this bundle; the window label decides what is rendered.
const isOverlay = getCurrentWindow().label === "overlay";
document.documentElement.classList.add(isOverlay ? "overlay-window" : "main-window");

function Root() {
  const { settings, update } = useSettings();
  if (!settings) return null;
  return (
    <I18nProvider language={settings.language}>
      {isOverlay ? <Overlay settings={settings} /> : <Dashboard settings={settings} update={update} />}
    </I18nProvider>
  );
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <Root />
  </React.StrictMode>,
);
