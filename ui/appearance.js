"use strict";
(() => {
  const palettes = [
    { id: "system", name: "Système", tone: "system" },
    { id: "ivory", name: "Ivoire", tone: "light" },
    { id: "snow", name: "Blanc", tone: "light" },
    { id: "graphite", name: "Noir", tone: "dark" },
    { id: "slate", name: "Ardoise", tone: "dark" },
    { id: "ocean", name: "Bleu", tone: "dark" },
    { id: "sage", name: "Sauge", tone: "light" },
    { id: "red", name: "Rouge", tone: "dark" },
    { id: "violet", name: "Violet", tone: "dark" },
    { id: "rose", name: "Rose", tone: "light" },
    { id: "amber", name: "Ambre", tone: "light" },
    { id: "mist", name: "Brume", tone: "light" },
  ];
  let preference = { palette: "system", motion: false };
  try {
    const saved = JSON.parse(
      localStorage.getItem("modshift.appearance") || "null",
    );
    if (saved && palettes.some((p) => p.id === saved.palette))
      preference = { palette: saved.palette, motion: saved.motion === true };
  } catch {}
  const media = matchMedia("(prefers-color-scheme: dark)");
  function apply() {
    document.documentElement.classList.add("applying-palette");
    const palette = palettes.find((p) => p.id === preference.palette);
    document.documentElement.dataset.palette = palette.id;
    document.documentElement.dataset.tone =
      palette.tone === "system"
        ? media.matches
          ? "dark"
          : "light"
        : palette.tone;
    document.documentElement.dataset.motion = preference.motion
      ? "reduced"
      : "system";
    requestAnimationFrame(() =>
      requestAnimationFrame(() =>
        document.documentElement.classList.remove("applying-palette"),
      ),
    );
  }
  function save() {
    try {
      localStorage.setItem("modshift.appearance", JSON.stringify(preference));
    } catch {}
    apply();
  }
  media.addEventListener("change", apply);
  apply();
  function icon(name) {
    const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("aria-hidden", "true");
    svg.setAttribute("class", "icon");
    const use = document.createElementNS("http://www.w3.org/2000/svg", "use");
    use.setAttribute(
      "href",
      name === "settings"
        ? "assets/settings.svg#settings"
        : "assets/icons.svg#" + name,
    );
    svg.append(use);
    return svg;
  }
  window.modshiftAppearance = {
    palettes,
    icon,
    current: () => palettes.find((p) => p.id === preference.palette),
    motion: () => preference.motion,
    setPalette: (id) => {
      if (palettes.some((p) => p.id === id)) {
        preference.palette = id;
        save();
      }
    },
    toggleMotion: () => {
      preference.motion = !preference.motion;
      save();
    },
  };
})();
