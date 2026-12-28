(function () {
  const NODES = [
    { id: "meta", brand: "Meta", person: "Zuckerberg", angleDeg: -145, isAnchor: false, initialConnected: false },
    { id: "google", brand: "Google", person: "Page", angleDeg: -90, isAnchor: false, initialConnected: false },
    { id: "xai", brand: "xAI", person: "Musk", angleDeg: -35, isAnchor: false, initialConnected: false },
    { id: "openai", brand: "OpenAI", person: "Altman", angleDeg: 28, isAnchor: false, initialConnected: true },
    { id: "anthropic", brand: "Anthropic", person: "Amodei", angleDeg: 90, isAnchor: false, initialConnected: false },
    { id: "bitxu", brand: "Bitxu", person: "Living Room", angleDeg: 152, isAnchor: true, initialConnected: true }
  ];

  const DEFAULT_LABELS = {
    coreTitle: "YOUR CONTEXT",
    coreSub: "Docs · Data · AI Memory · Vault",
    livingRoom: "Living Room",
    orbitTags: ["Docs", "Data", "AI Memory", "Vault"]
  };

  let canvas = null;
  let ctx = null;
  let rafId = null;
  let resizeObserver = null;
  let width = 520;
  let height = 430;
  let dpr = 1;
  let t = 0;
  let mode = "sovereign"; // "sovereign" | "captive"
  let labels = Object.assign({}, DEFAULT_LABELS);
  let onStateChange = null;
  let hoveredId = null;
  let swapIndex = 3; // openai
  let reducedMotion = false;
  let particles = [];
  let pulses = [];
  let nodeStates = {};
  let nodePositions = [];

  function initNodes() {
    nodeStates = {};
    NODES.forEach((n) => {
      nodeStates[n.id] = { connected: n.initialConnected };
    });
  }

  function initParticles() {
    particles = [];
    const count = 72;
    for (let i = 0; i < count; i++) {
      const a = (Math.PI * 2 * i) / count + (Math.random() - 0.5) * 0.2;
      const rNorm = 0.24 + Math.random() * 0.62;
      particles.push({
        angle: a,
        rNorm: rNorm,
        speed: (0.0022 + Math.random() * 0.0032) * (i % 2 === 0 ? 1 : -1),
        size: 1.5 + Math.random() * 2.1,
        targetIdx: i % 5, // only oligarch nodes (0..4) siphon in captive mode
        phase: Math.random() * Math.PI * 2,
        travel: Math.random(),
        travelSpeed: 0.004 + Math.random() * 0.0055,
        homeX: 0,
        homeY: 0,
        x: width / 2,
        y: height / 2
      });
    }
  }

  function getActiveTool() {
    const ext = NODES.filter((n) => !n.isAnchor && nodeStates[n.id] && nodeStates[n.id].connected);
    if (ext.length === 0) return null;
    return ext[0].brand + " · " + ext[0].person;
  }

  function emitState() {
    if (typeof onStateChange !== "function") return;
    const connectedCount = NODES.filter((n) => !n.isAnchor && nodeStates[n.id] && nodeStates[n.id].connected).length;
    onStateChange({
      mode: mode,
      connectedCount: connectedCount,
      activeTool: getActiveTool()
    });
  }

  function addPulse(color) {
    pulses.push({ radius: 0.08, alpha: 0.65, color: color || "#34d399" });
    if (pulses.length > 6) pulses.shift();
  }

  function computeLayout() {
    const cx = width * 0.5;
    const cy = height * 0.5;
    const minDim = Math.min(width, height);
    const orbitR = minDim * 0.37;
    const shieldR = minDim * 0.215;
    nodePositions = NODES.map((n, idx) => {
      const wobble = reducedMotion ? 0 : Math.sin(t * 0.9 + idx * 1.15) * 3.5;
      const rad = (n.angleDeg * Math.PI) / 180;
      const r = orbitR + (n.isAnchor ? -minDim * 0.015 : wobble);
      return {
        node: n,
        x: cx + Math.cos(rad) * r,
        y: cy + Math.sin(rad) * r
      };
    });
    return { cx, cy, minDim, orbitR, shieldR };
  }

  function resize() {
    if (!canvas || !canvas.parentElement) return;
    const rect = canvas.parentElement.getBoundingClientRect();
    width = Math.max(260, Math.round(rect.width));
    height = Math.max(300, Math.min(460, Math.round(rect.height || 410)));
    dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    canvas.style.width = width + "px";
    canvas.style.height = height + "px";
    if (ctx) ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }

  function drawBackground(cx, cy, minDim) {
    ctx.clearRect(0, 0, width, height);

    const bg = ctx.createRadialGradient(cx, cy, minDim * 0.04, cx, cy, minDim * 0.72);
    if (mode === "sovereign") {
      bg.addColorStop(0, "rgba(26, 107, 82, 0.28)");
      bg.addColorStop(0.5, "rgba(14, 34, 28, 0.55)");
      bg.addColorStop(1, "rgba(11, 18, 16, 0)");
    } else {
      bg.addColorStop(0, "rgba(200, 75, 49, 0.2)");
      bg.addColorStop(0.5, "rgba(38, 18, 15, 0.5)");
      bg.addColorStop(1, "rgba(11, 18, 16, 0)");
    }
    ctx.fillStyle = bg;
    ctx.fillRect(0, 0, width, height);

    // Subtle architectural grid dots
    ctx.fillStyle = "rgba(180, 224, 206, 0.06)";
    const step = 32;
    for (let x = step / 2; x < width; x += step) {
      for (let y = step / 2; y < height; y += step) {
        ctx.fillRect(x, y, 1.2, 1.2);
      }
    }
  }

  function drawRings(cx, cy, orbitR, shieldR) {
    // Outer orbit track
    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, orbitR, 0, Math.PI * 2);
    ctx.strokeStyle = mode === "sovereign" ? "rgba(126, 214, 178, 0.14)" : "rgba(232, 121, 92, 0.16)";
    ctx.setLineDash([4, 7]);
    ctx.lineWidth = 1;
    ctx.stroke();
    ctx.restore();

    // Expanding calm pulses
    for (let i = pulses.length - 1; i >= 0; i--) {
      const p = pulses[i];
      const rad = p.radius * Math.min(width, height);
      ctx.save();
      ctx.beginPath();
      ctx.arc(cx, cy, rad, 0, Math.PI * 2);
      ctx.strokeStyle = p.color;
      ctx.globalAlpha = p.alpha;
      ctx.lineWidth = 1.6;
      ctx.stroke();
      ctx.restore();
      if (!reducedMotion) {
        p.radius += 0.0085;
        p.alpha -= 0.011;
      }
      if (p.alpha <= 0.02 || p.radius > 0.65) {
        pulses.splice(i, 1);
      }
    }

    // Inner Zero-Knowledge Shield
    ctx.save();
    if (mode === "sovereign") {
      const breath = reducedMotion ? 0 : Math.sin(t * 1.4) * 3;
      const r = shieldR + breath;

      const glow = ctx.createRadialGradient(cx, cy, r * 0.25, cx, cy, r * 1.18);
      glow.addColorStop(0, "rgba(52, 211, 153, 0.2)");
      glow.addColorStop(0.7, "rgba(26, 107, 82, 0.12)");
      glow.addColorStop(1, "rgba(26, 107, 82, 0)");
      ctx.fillStyle = glow;
      ctx.beginPath();
      ctx.arc(cx, cy, r * 1.18, 0, Math.PI * 2);
      ctx.fill();

      ctx.beginPath();
      ctx.arc(cx, cy, r, 0, Math.PI * 2);
      ctx.strokeStyle = "rgba(110, 231, 183, 0.62)";
      ctx.lineWidth = 2;
      ctx.stroke();

      // Rotating segmented outer arc
      ctx.translate(cx, cy);
      ctx.rotate(t * 0.18);
      for (let i = 0; i < 4; i++) {
        const start = i * (Math.PI / 2) + 0.18;
        ctx.beginPath();
        ctx.arc(0, 0, r + 9, start, start + Math.PI / 2 - 0.36);
        ctx.strokeStyle = "rgba(110, 231, 183, 0.34)";
        ctx.lineWidth = 1.4;
        ctx.stroke();
      }
    } else {
      // Fractured shield in Captive mode
      const r = shieldR * 0.9;
      ctx.translate(cx, cy);
      ctx.rotate(-t * 0.08);
      for (let i = 0; i < 5; i++) {
        const start = i * ((Math.PI * 2) / 5) + 0.25;
        ctx.beginPath();
        ctx.arc(0, 0, r, start, start + 0.62);
        ctx.strokeStyle = "rgba(229, 107, 78, 0.35)";
        ctx.setLineDash([5, 6]);
        ctx.lineWidth = 1.5;
        ctx.stroke();
      }
    }
    ctx.restore();
  }

  function drawTethers(cx, cy, shieldR) {
    nodePositions.forEach((pos, idx) => {
      const n = pos.node;
      const connected = nodeStates[n.id] && nodeStates[n.id].connected;
      const dx = pos.x - cx;
      const dy = pos.y - cy;
      const dist = Math.hypot(dx, dy) || 1;
      const ux = dx / dist;
      const uy = dy / dist;
      const startX = cx + ux * (shieldR + (mode === "sovereign" ? 4 : -6));
      const startY = cy + uy * (shieldR + (mode === "sovereign" ? 4 : -6));

      ctx.save();
      if (n.isAnchor) {
        // Sovereign anchor tether (always firm emerald)
        ctx.beginPath();
        ctx.moveTo(cx + ux * (shieldR * 0.85), cy + uy * (shieldR * 0.85));
        ctx.lineTo(pos.x, pos.y);
        ctx.strokeStyle = mode === "sovereign" ? "rgba(110, 231, 183, 0.68)" : "rgba(110, 231, 183, 0.22)";
        ctx.lineWidth = mode === "sovereign" ? 2.2 : 1.2;
        ctx.stroke();

        if (!reducedMotion && mode === "sovereign") {
          const p = (t * 0.45) % 1;
          const px = pos.x - (pos.x - startX) * p;
          const py = pos.y - (pos.y - startY) * p;
          ctx.beginPath();
          ctx.arc(px, py, 3, 0, Math.PI * 2);
          ctx.fillStyle = "#6ee7b7";
          ctx.fill();
        }
      } else if (mode === "captive") {
        // Siphoning streams from center out to oligarchs
        ctx.beginPath();
        ctx.moveTo(cx, cy);
        ctx.lineTo(pos.x, pos.y);
        ctx.strokeStyle = "rgba(229, 107, 78, 0.48)";
        ctx.lineWidth = 1.6;
        ctx.stroke();
      } else if (connected) {
        // Read-scoped MCP dashed line only to outer edge of shield
        ctx.beginPath();
        ctx.moveTo(startX, startY);
        ctx.lineTo(pos.x, pos.y);
        ctx.setLineDash([5, 6]);
        ctx.lineDashOffset = reducedMotion ? 0 : -t * 18;
        ctx.strokeStyle = "rgba(110, 231, 183, 0.56)";
        ctx.lineWidth = 1.5;
        ctx.stroke();
        ctx.setLineDash([]);

        if (!reducedMotion) {
          const p = (t * 0.55 + idx * 0.2) % 1;
          const px = startX + (pos.x - startX) * p;
          const py = startY + (pos.y - startY) * p;
          ctx.beginPath();
          ctx.arc(px, py, 2.7, 0, Math.PI * 2);
          ctx.fillStyle = "#a7f3d0";
          ctx.fill();
        }
      } else {
        // Quietly detached
        ctx.beginPath();
        ctx.moveTo(startX + ux * 18, startY + uy * 18);
        ctx.lineTo(pos.x - ux * 22, pos.y - uy * 22);
        ctx.setLineDash([2, 9]);
        ctx.strokeStyle = "rgba(180, 198, 190, 0.14)";
        ctx.lineWidth = 1;
        ctx.stroke();
      }
      ctx.restore();
    });
  }

  function drawParticles(cx, cy, shieldR) {
    particles.forEach((pt) => {
      if (!reducedMotion) {
        pt.angle += pt.speed;
        pt.travel = (pt.travel + pt.travelSpeed) % 1;
      }
      const localR = shieldR * 0.84 * pt.rNorm + (reducedMotion ? 0 : Math.sin(t * 1.3 + pt.phase) * 2.5);
      pt.homeX = cx + Math.cos(pt.angle) * localR;
      pt.homeY = cy + Math.sin(pt.angle) * localR;

      let tx = pt.homeX;
      let ty = pt.homeY;
      let fill = "rgba(167, 243, 208, 0.82)";

      if (mode === "captive") {
        const target = nodePositions[pt.targetIdx];
        if (target) {
          const p = pt.travel;
          tx = cx + (target.x - cx) * p;
          ty = cy + (target.y - cy) * p;
          fill = p > 0.35 ? "rgba(244, 132, 95, 0.82)" : "rgba(232, 169, 126, 0.58)";
        }
      }

      const ease = reducedMotion ? 1 : 0.085;
      pt.x += (tx - pt.x) * ease;
      pt.y += (ty - pt.y) * ease;

      ctx.beginPath();
      ctx.arc(pt.x, pt.y, pt.size, 0, Math.PI * 2);
      ctx.fillStyle = fill;
      ctx.fill();
    });
  }

  function drawCenterCore(cx, cy, shieldR) {
    // Solid subtle inner disk for legible label
    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, shieldR * 0.54, 0, Math.PI * 2);
    ctx.fillStyle = mode === "sovereign" ? "rgba(10, 26, 21, 0.88)" : "rgba(28, 16, 14, 0.72)";
    ctx.fill();
    ctx.strokeStyle = mode === "sovereign" ? "rgba(110, 231, 183, 0.45)" : "rgba(229, 107, 78, 0.32)";
    ctx.lineWidth = 1.25;
    ctx.stroke();

    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.font = "700 11px ui-monospace, SFMono-Regular, Menlo, Monaco, monospace";
    ctx.fillStyle = mode === "sovereign" ? "#ecfdf5" : "#fca5a5";
    ctx.fillText(labels.coreTitle || DEFAULT_LABELS.coreTitle, cx, cy - 5);

    ctx.font = "500 9.5px -apple-system, BlinkMacSystemFont, 'Inter', sans-serif";
    ctx.fillStyle = mode === "sovereign" ? "rgba(167, 243, 208, 0.78)" : "rgba(252, 165, 165, 0.55)";
    ctx.fillText(
      mode === "sovereign" ? "bitXu Core · 100%" : "0% Ownership",
      cx,
      cy + 10
    );
    ctx.restore();

    // Subtle orbiting category pills inside shield
    const tags = labels.orbitTags || DEFAULT_LABELS.orbitTags;
    ctx.save();
    ctx.font = "600 9.5px ui-monospace, SFMono-Regular, Menlo, Monaco, monospace";
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    tags.forEach((tag, i) => {
      const a = (Math.PI * 2 * i) / tags.length + (reducedMotion ? 0.35 : t * 0.14);
      const tr = shieldR * 0.78;
      const x = cx + Math.cos(a) * tr;
      const y = cy + Math.sin(a) * tr;
      ctx.fillStyle = mode === "sovereign" ? "rgba(209, 250, 229, 0.72)" : "rgba(244, 132, 95, 0.32)";
      ctx.fillText(tag, x, y);
    });
    ctx.restore();
  }

  function drawRoundedRect(x, y, w, h, r) {
    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.lineTo(x + w - r, y);
    ctx.quadraticCurveTo(x + w, y, x + w, y + r);
    ctx.lineTo(x + w, y + h - r);
    ctx.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
    ctx.lineTo(x + r, y + h);
    ctx.quadraticCurveTo(x, y + h, x, y + h - r);
    ctx.lineTo(x, y + r);
    ctx.quadraticCurveTo(x, y, x + r, y);
    ctx.closePath();
  }

  function drawNodes() {
    nodePositions.forEach((pos) => {
      const n = pos.node;
      const connected = nodeStates[n.id] && nodeStates[n.id].connected;
      const isHovered = hoveredId === n.id;
      const subText = n.isAnchor ? (labels.livingRoom || DEFAULT_LABELS.livingRoom) : n.person;

      const pillW = Math.max(92, Math.max(n.brand.length, subText.length) * 6.8 + 26);
      const pillH = 38;
      const px = pos.x - pillW / 2;
      const py = pos.y - pillH / 2;

      ctx.save();
      drawRoundedRect(px, py, pillW, pillH, 10);

      if (n.isAnchor) {
        ctx.fillStyle = mode === "sovereign" ? "rgba(18, 56, 44, 0.96)" : "rgba(22, 34, 30, 0.78)";
        ctx.strokeStyle = mode === "sovereign" ? "rgba(110, 231, 183, 0.85)" : "rgba(110, 231, 183, 0.35)";
        ctx.lineWidth = isHovered ? 2.2 : 1.6;
      } else if (mode === "captive") {
        ctx.fillStyle = "rgba(56, 22, 17, 0.94)";
        ctx.strokeStyle = isHovered ? "rgba(251, 146, 60, 0.95)" : "rgba(229, 107, 78, 0.78)";
        ctx.lineWidth = isHovered ? 2 : 1.4;
      } else if (connected) {
        ctx.fillStyle = "rgba(19, 44, 36, 0.94)";
        ctx.strokeStyle = isHovered ? "rgba(167, 243, 208, 0.95)" : "rgba(110, 231, 183, 0.72)";
        ctx.lineWidth = isHovered ? 2 : 1.5;
      } else {
        ctx.fillStyle = "rgba(20, 28, 25, 0.82)";
        ctx.strokeStyle = isHovered ? "rgba(209, 250, 229, 0.55)" : "rgba(160, 178, 170, 0.25)";
        ctx.lineWidth = 1.2;
      }

      ctx.fill();
      ctx.stroke();

      // Status dot
      ctx.beginPath();
      ctx.arc(px + 11, pos.y, 3.2, 0, Math.PI * 2);
      if (n.isAnchor) {
        ctx.fillStyle = "#34d399";
      } else if (mode === "captive") {
        ctx.fillStyle = "#f97316";
      } else {
        ctx.fillStyle = connected ? "#6ee7b7" : "rgba(160, 178, 170, 0.45)";
      }
      ctx.fill();

      ctx.textAlign = "left";
      ctx.textBaseline = "middle";
      ctx.font = "700 11px -apple-system, BlinkMacSystemFont, 'Inter', sans-serif";
      ctx.fillStyle = n.isAnchor || connected || mode === "captive" ? "#f4f7f5" : "rgba(210, 220, 215, 0.58)";
      ctx.fillText(n.brand, px + 20, pos.y - 6.5);

      ctx.font = "500 9.5px ui-monospace, SFMono-Regular, Menlo, Monaco, monospace";
      ctx.fillStyle =
        n.isAnchor
          ? "rgba(110, 231, 183, 0.88)"
          : mode === "captive"
          ? "rgba(253, 186, 116, 0.86)"
          : connected
          ? "rgba(167, 243, 208, 0.78)"
          : "rgba(160, 178, 170, 0.44)";
      ctx.fillText(subText, px + 20, pos.y + 7.5);
      ctx.restore();
    });
  }

  function renderFrame() {
    if (!ctx) return;
    if (!reducedMotion) t += 0.016;
    const layout = computeLayout();
    drawBackground(layout.cx, layout.cy, layout.minDim);
    drawRings(layout.cx, layout.cy, layout.orbitR, layout.shieldR);
    drawTethers(layout.cx, layout.cy, layout.shieldR);
    drawParticles(layout.cx, layout.cy, layout.shieldR);
    drawCenterCore(layout.cx, layout.cy, layout.shieldR);
    drawNodes();
    if (!reducedMotion) {
      rafId = window.requestAnimationFrame(renderFrame);
    }
  }

  function hitTest(clientX, clientY) {
    if (!canvas) return null;
    const rect = canvas.getBoundingClientRect();
    const x = clientX - rect.left;
    const y = clientY - rect.top;
    for (let i = 0; i < nodePositions.length; i++) {
      const pos = nodePositions[i];
      if (Math.abs(x - pos.x) <= 58 && Math.abs(y - pos.y) <= 24) {
        return pos.node;
      }
    }
    return null;
  }

  function handlePointerMove(e) {
    const hit = hitTest(e.clientX, e.clientY);
    hoveredId = hit && !hit.isAnchor ? hit.id : null;
    if (canvas) canvas.style.cursor = hoveredId ? "pointer" : "default";
    if (reducedMotion) renderFrame();
  }

  function handleClick(e) {
    const hit = hitTest(e.clientX, e.clientY);
    if (!hit || hit.isAnchor) return;
    if (mode === "captive") {
      mode = "sovereign";
    }
    nodeStates[hit.id].connected = !nodeStates[hit.id].connected;
    addPulse(nodeStates[hit.id].connected ? "#6ee7b7" : "#34d399");
    emitState();
    if (reducedMotion) renderFrame();
  }

  window.BITXU_FX = {
    init: function (canvasEl, stateCb) {
      if (!canvasEl) return;
      canvas = canvasEl;
      ctx = canvas.getContext("2d");
      if (!ctx) return;
      onStateChange = stateCb || null;
      reducedMotion =
        typeof window.matchMedia === "function" &&
        window.matchMedia("(prefers-reduced-motion: reduce)").matches;

      initNodes();
      resize();
      initParticles();

      canvas.addEventListener("pointermove", handlePointerMove);
      canvas.addEventListener("click", handleClick);
      canvas.addEventListener("pointerleave", function () {
        hoveredId = null;
        canvas.style.cursor = "default";
      });

      if (typeof ResizeObserver === "function") {
        resizeObserver = new ResizeObserver(function () {
          resize();
          if (reducedMotion) renderFrame();
        });
        if (canvas.parentElement) resizeObserver.observe(canvas.parentElement);
      } else {
        window.addEventListener("resize", resize);
      }

      if (rafId) window.cancelAnimationFrame(rafId);
      addPulse("#34d399");
      emitState();
      renderFrame();
    },

    setMode: function (nextMode) {
      mode = nextMode === "captive" ? "captive" : "sovereign";
      addPulse(mode === "sovereign" ? "#34d399" : "#e56b4e");
      emitState();
      if (reducedMotion) renderFrame();
    },

    setLabels: function (nextLabels) {
      if (!nextLabels) return;
      labels = Object.assign({}, DEFAULT_LABELS, nextLabels);
      emitState();
      if (reducedMotion) renderFrame();
    },

    unplugOligarchs: function () {
      mode = "sovereign";
      NODES.forEach((n) => {
        if (!n.isAnchor) nodeStates[n.id].connected = false;
      });
      addPulse("#34d399");
      addPulse("#6ee7b7");
      emitState();
      if (reducedMotion) renderFrame();
    },

    swapActiveAi: function () {
      mode = "sovereign";
      const extNodes = NODES.filter((n) => !n.isAnchor);
      swapIndex = (swapIndex + 1) % extNodes.length;
      const next = extNodes[swapIndex];
      extNodes.forEach((n) => {
        nodeStates[n.id].connected = n.id === next.id;
      });
      addPulse("#6ee7b7");
      emitState();
      if (reducedMotion) renderFrame();
    }
  };
})();
