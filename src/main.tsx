import React from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App";
import "./styles.css";

function currentLabel(): string {
  const fromQuery = new URLSearchParams(window.location.search).get("window");
  if (fromQuery) return fromQuery;
  try {
    return getCurrentWindow().label;
  } catch {
    return "settings";
  }
}

const label = currentLabel();
document.documentElement.dataset.window = label;

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App windowLabel={label} />
  </React.StrictMode>,
);
