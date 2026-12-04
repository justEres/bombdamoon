// Rückmeldung während Download und Initialisierung; kein Gameplay in JavaScript.
export default function initialize() {
  const status = document.getElementById("loading");
  const start = document.getElementById("start-game");
  const fail = (error) => {
    status.hidden = false;
    status.textContent = "Das Spiel konnte nicht starten. Bitte WebGL2-Unterstützung prüfen; Details stehen in der Browserkonsole.";
    console.error("Bomb da moon konnte nicht starten:", error);
  };
  return {
    onStart() { status.textContent = "Spiel wird geladen …"; },
    onProgress({ current, total }) {
      if (total > 0) {
        status.textContent = `Spiel wird geladen … ${Math.round(current / total * 100)} %`;
      }
    },
    onSuccess() {
      status.textContent = "Bereit – zum Spielen starten.";
      start.hidden = false;
      start.addEventListener("click", () => {
        try {
          // Der AudioContext entsteht innerhalb dieses echten Klicks. Damit
          // funktionieren auch Browser mit strikter Autoplay-Sperre.
          window.wasmBindings.start_game();
          start.hidden = true;
          status.hidden = true;
          document.getElementById("bombdamoon").focus();
        } catch (error) { fail(error); }
      }, { once: true });
    },
    onFailure: fail,
  };
}
