(function () {
  const states = {
    open: {
      pill: "Lid: Open",
      mainActive: true,
      extActive: false,
      elOn: true,
      mainText: "RAZR V3 Micro-Kernel v0.1\n176x220 TFT · 262K Rgb666\nSignal: GSM 850/900/1800/1900\nGPRS Class 10 · BT 1.2 Ready",
      extText: "CLI Standby\n96x80 CSTN · 65K\n[Routed to Main LCD]",
      keypadText: "Blue EL Etched Keypad: ON (100% PWM)",
    },
    closed: {
      pill: "Lid: Closed",
      mainActive: false,
      extActive: true,
      elOn: false,
      mainText: "Main TFT: Sleep\nPower Gated (PMU BA700)\nLid Hall Sensor: Closed",
      extText: "12:04 PM · 100% BA700\nCaller ID: +1-555-0199\n24-ch / MP3 Ring Active",
      keypadText: "Blue EL Etched Keypad: OFF (Power Saved)",
    },
    mirror: {
      pill: "Lid: Closed + Mirror",
      mainActive: false,
      extActive: true,
      elOn: false,
      mainText: "Main TFT: Sleep\nCameraMedia Server Active",
      extText: "VGA 0.3MP Self-Portrait\n640x480 · Zoom 4x\nP2kFs 5.5MB Save Ready",
      keypadText: "Blue EL Etched Keypad: OFF (External Mirror)",
    },
  };

  const pillEl = document.getElementById("clamshell-pill");
  const mainBox = document.getElementById("lcd-main");
  const extBox = document.getElementById("lcd-ext");
  const mainText = document.getElementById("lcd-main-text");
  const extText = document.getElementById("lcd-ext-text");
  const keypadBar = document.getElementById("keypad-bar");
  const modeButtons = document.querySelectorAll("[data-razr-mode]");

  function applyMode(modeKey) {
    const cfg = states[modeKey];
    if (!cfg) return;

    pillEl.textContent = cfg.pill;
    mainText.textContent = cfg.mainText;
    extText.textContent = cfg.extText;
    keypadBar.textContent = cfg.keypadText;

    mainBox.classList.toggle("active", cfg.mainActive);
    mainBox.classList.toggle("inactive", !cfg.mainActive);
    extBox.classList.toggle("active", cfg.extActive);
    extBox.classList.toggle("inactive", !cfg.extActive);

    keypadBar.classList.toggle("el-on", cfg.elOn);
    keypadBar.classList.toggle("el-off", !cfg.elOn);

    modeButtons.forEach((btn) => {
      btn.classList.toggle("selected", btn.getAttribute("data-razr-mode") === modeKey);
    });
  }

  modeButtons.forEach((btn) => {
    btn.addEventListener("click", () => applyMode(btn.getAttribute("data-razr-mode")));
  });

  const tabButtons = document.querySelectorAll("[data-cocomo-tab]");
  const panelCode = document.getElementById("cocomo-panel-code");
  const panelAll = document.getElementById("cocomo-panel-all");

  tabButtons.forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.getAttribute("data-cocomo-tab");
      tabButtons.forEach((b) => b.classList.toggle("active", b === btn));
      panelCode.classList.toggle("hidden", target !== "code");
      panelAll.classList.toggle("hidden", target !== "all");
    });
  });

  applyMode("open");
})();
