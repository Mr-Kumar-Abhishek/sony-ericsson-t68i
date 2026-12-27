(function () {
  const modes = {
    standby: {
      pill: "Joystick: Standby",
      text: "Sony Ericsson T68i · Arctic Blue\nGSM 900/1800/1900 · GPRS Class 4\nBST-14: 100% (300h Standby)\nT68Fs: 1 MB Shared Dynamic Flash",
    },
    communicam: {
      pill: "MCA-25: Attached",
      text: "MCA-25 CommuniCam Clip-On Active\nCapture: 640x480 VGA (36,864 B)\nSaved -> T68Fs Media Store\nMMS Ready over GPRS Class 4 (3+1)",
    },
    game: {
      pill: "Game: Erix Running",
      text: "Built-In Game: Erix\n5-Way Joystick Navigation Active\nBT 1.0b / IrDA Score Share Ready\n[Press Incoming Call to test pause]",
    },
    call: {
      pill: "Call: Photo Call #77",
      text: "Incoming Call: Caller #77\nErix Auto-Paused & State Saved!\n101x80 STN: Photo Call Rendered\nAudio: Monophonic Ring (880 Hz)",
    },
  };

  const pillEl = document.getElementById("t68i-pill");
  const textEl = document.getElementById("t68i-screen-text");
  const buttons = document.querySelectorAll("[data-t68i-mode]");

  function applyMode(key) {
    const cfg = modes[key];
    if (!cfg) return;
    pillEl.textContent = cfg.pill;
    textEl.textContent = cfg.text;
    buttons.forEach((b) => b.classList.toggle("selected", b.getAttribute("data-t68i-mode") === key));
  }

  buttons.forEach((b) => b.addEventListener("click", () => applyMode(b.getAttribute("data-t68i-mode"))));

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

  applyMode("standby");
})();
