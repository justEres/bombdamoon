// Website und Spiel kommunizieren nur über zwei Ereignisse. Gameplay bleibt in Rust.
const section = document.getElementById("leaderboard");
const platformFilters = [...document.querySelectorAll('input[name="board-platform"]')];
const difficultyFilters = [...document.querySelectorAll('input[name="board-difficulty"]')];
const loadMore = document.getElementById("load-more-board");
const rows = document.getElementById("board-rows");
const notice = document.getElementById("board-status");
const form = document.getElementById("score-form");
const player = document.getElementById("player-name");
const finishLabel = document.getElementById("score-summary");
const submit = document.getElementById("submit-score");
let generation = 0;
let boardRequest = 0;
let loadedEntries = 0;
const platformLabels = { browser: "Browser", desktop: "Desktop" };
const difficultyLabels = { easy: "Leicht", normal: "Normal", hard: "Schwer" };
let runToken = null;
let runStart = Promise.resolve(null);
let pendingScore = null;
let scorePlatform = "browser";
let scoreDifficulty = "normal";

try { player.value = localStorage.getItem("bombdamoon-player-name") || ""; } catch { /* Optional. */ }

async function api(path, body) {
  const response = await fetch(path, {
    method: body === undefined ? "GET" : "POST",
    headers: body === undefined ? {} : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
    cache: "no-store",
  });
  const data = await response.json().catch(() => null);
  if (!response.ok) throw new Error(data?.error || "Das Leaderboard ist momentan nicht erreichbar.");
  return data;
}
function time(ms) {
  return `${Math.floor(ms / 60000)}:${String(Math.floor(ms / 1000) % 60).padStart(2, "0")},${Math.floor(ms / 100) % 10}`;
}
async function refreshBoard(append = false) {
  const request = ++boardRequest;
  if (!append) {
    rows.replaceChildren();
    loadedEntries = 0;
    loadMore.hidden = true;
  }
  const platforms = platformFilters.filter(input => input.checked).map(input => input.value);
  const difficulties = difficultyFilters.filter(input => input.checked).map(input => input.value);
  if (!platforms.length || !difficulties.length) {
    notice.textContent = "Keine Kategorien ausgewählt.";
    loadMore.hidden = true;
    return;
  }
  loadMore.disabled = true;
  notice.textContent = "Bestenliste wird geladen …";
  const query = new URLSearchParams({
    platform: platforms.join(","), difficulty: difficulties.join(","),
    offset: String(loadedEntries), limit: "100",
  });
  try {
    const data = await api(`/api/leaderboard?${query}`);
    if (request !== boardRequest) return;
    data.entries.forEach((entry, index) => {
      const row = document.createElement("tr");
      // Nie Spielernamen als HTML einsetzen. Alle Kategorien stehen gemeinsam
      // nach Spielzeit sortiert da; Filter werden bereits vor Pagination angewandt.
      [data.offset + index + 1, entry.name, time(entry.elapsed_ms),
        platformLabels[entry.platform] || entry.platform,
        difficultyLabels[entry.difficulty] || entry.difficulty].forEach(value => {
        const cell = document.createElement("td");
        cell.textContent = String(value);
        row.append(cell);
      });
      rows.append(row);
    });
    loadedEntries = data.offset + data.entries.length;
    loadMore.hidden = loadedEntries >= data.total || !data.entries.length;
    loadMore.disabled = false;
    notice.textContent = data.total
      ? `${loadedEntries} von ${data.total} Einträgen, nach Spielzeit sortiert.`
      : "Noch keine Einträge für diese Auswahl – hol dir den ersten Platz!";
  } catch {
    if (request === boardRequest) {
      notice.textContent = "Leaderboard offline. Du kannst ganz normal weiterspielen.";
      loadMore.disabled = false;
    }
  }
}

async function startRun(selectedDifficulty) {
  const current = ++generation;
  runToken = null;
  pendingScore = null;
  form.hidden = true;
  scorePlatform = "browser";
  scoreDifficulty = ["easy", "normal", "hard"].includes(selectedDifficulty) ? selectedDifficulty : "normal";
  submit.disabled = false;
  runStart = api("/api/runs", { platform: "browser", difficulty: scoreDifficulty })
    .then(data => {
      if (generation !== current) return null;
      runToken = data.run_token;
      return runToken;
    })
    .catch(() => null);
  return runStart;
}
async function finishRun(elapsedMs) {
  const current = generation;
  const token = await runStart;
  if (generation !== current) return;
  if (!token || !Number.isSafeInteger(elapsedMs) || elapsedMs <= 0) {
    notice.textContent = "Geschafft! Für diese Offline-Partie ist kein Leaderboard-Eintrag verfügbar.";
    return;
  }
  pendingScore = { run_token: token, elapsed_ms: elapsedMs };
  showForm();
}
function showForm() {
  // Die persönliche Partie verändert die vom Besucher gewählten Filter nicht.
  finishLabel.textContent = `Geschafft in ${time(pendingScore.elapsed_ms)} (${platformLabels[scorePlatform]} · ${difficultyLabels[scoreDifficulty]})! Trage deinen Namen ein:`;
  form.hidden = false;
  submit.disabled = false;
  refreshBoard();
  section.scrollIntoView({ behavior: "smooth", block: "start" });
  player.focus({ preventScroll: true });
}
form.addEventListener("submit", async event => {
  event.preventDefault();
  if (!pendingScore || submit.disabled) return;
  const current = generation;
  const name = player.value.trim();
  submit.disabled = true;
  finishLabel.textContent = "Eintrag wird gespeichert …";
  try {
    await api("/api/leaderboard", { ...pendingScore, name });
    if (current !== generation) return;
    pendingScore = null;
    try { localStorage.setItem("bombdamoon-player-name", name); } catch { /* Optional. */ }
    form.hidden = true;
    await refreshBoard();
    notice.textContent = "Dein Ergebnis wurde eingetragen!";
  } catch (error) {
    if (current === generation) {
      finishLabel.textContent = error.message;
      submit.disabled = false;
    }
  }
});
[...platformFilters, ...difficultyFilters].forEach(input => input.addEventListener("change", () => refreshBoard()));
document.getElementById("refresh-board").addEventListener("click", () => refreshBoard());
loadMore.addEventListener("click", () => refreshBoard(true));
window.addEventListener("bombdamoon:run-start", event => startRun(event.detail?.difficulty));
window.addEventListener("bombdamoon:run-finish", event => finishRun(event.detail?.elapsed_ms));
window.addEventListener("bombdamoon:leaderboard-open", () => {
  section.scrollIntoView({ behavior: "smooth", block: "start" });
  if (pendingScore) player.focus({ preventScroll: true });
  else refreshBoard();
});
window.bombdamoonLeaderboard = { startRun, finishRun };

// Der Desktop startet die Online-Partie selbst und öffnet nach dem Sieg diesen
// Link. Token sofort aus der Adresszeile entfernen (zusätzlich no-referrer).
const url = new URL(location.href);
if (url.searchParams.has("run_token")) {
  const token = url.searchParams.get("run_token");
  const elapsed = Number(url.searchParams.get("elapsed_ms"));
  const selectedDifficulty = url.searchParams.get("difficulty");
  ["run_token", "elapsed_ms", "difficulty"].forEach(key => url.searchParams.delete(key));
  history.replaceState(null, "", url.pathname + url.search + url.hash);
  if (/^[0-9a-f]{32}$/i.test(token || "") && Number.isSafeInteger(elapsed) && elapsed > 0) {
    scorePlatform = "desktop";
    scoreDifficulty = ["easy", "normal", "hard"].includes(selectedDifficulty) ? selectedDifficulty : "normal";
    pendingScore = { run_token: token, elapsed_ms: elapsed };
    showForm();
  } else {
    notice.textContent = "Der Ergebnis-Link ist ungültig. Bitte im Spiel erneut öffnen.";
  }
} else {
  refreshBoard();
}
