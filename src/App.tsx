import CharacterView from "./character/CharacterView";
import SettingsApp from "./settings/SettingsApp";

export default function App({ windowLabel }: { windowLabel: string }) {
  if (windowLabel === "character") return <CharacterView />;
  return <SettingsApp />;
}
