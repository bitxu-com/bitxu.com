(function () {
  const NODES = [
    {
      id: "meta",
      brand: "Meta",
      person: "Zuckerberg",
      siloId: "A",
      angleDeg: -145,
      siloRgb: "249, 115, 22",
      isAnchor: false,
      initialConnected: false
    },
    {
      id: "google",
      brand: "Google",
      person: "Page",
      siloId: "B",
      angleDeg: -90,
      siloRgb: "245, 158, 11",
      isAnchor: false,
      initialConnected: false
    },
    {
      id: "xai",
      brand: "xAI",
      person: "Musk",
      siloId: "C",
      angleDeg: -35,
      siloRgb: "239, 68, 68",
      isAnchor: false,
      initialConnected: false
    },
    {
      id: "openai",
      brand: "OpenAI",
      person: "Altman",
      siloId: "D",
      angleDeg: 28,
      siloRgb: "236, 72, 153",
      isAnchor: false,
      initialConnected: true
    },
    {
      id: "anthropic",
      brand: "Anthropic",
      person: "Amodei",
      siloId: "E",
      angleDeg: 90,
      siloRgb: "234, 88, 12",
      isAnchor: false,
      initialConnected: false
    },
    {
      id: "bitxu",
      brand: "Bitxu",
      person: "Living Room",
      siloId: "",
      angleDeg: 152,
      siloRgb: "52, 211, 153",
      isAnchor: true,
      initialConnected: true
    }
  ];

  const DEFAULT_LABELS = {
    coreTitle: "YOUR CONTEXT",
    coreSub: "Docs · Data · AI Memory · Vault",
    livingRoom: "Living Room",
    orbitTags: ["Docs", "Data", "Memory", "Vault"],
    personTitle: "YOU",
    personSubCaptive: "5 separate contexts",
    siloPrefix: "Context"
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
  let siloFactor = 0; // 0 = sovereign unified core, 1 = captive 5 isolated silos around YOU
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
    const count = 75;
    for (let i = 0; i < count; i++) {
      const a = (Math.PI * 2 * i) / count + (Math.random() - 0.5) * 0.25;
      const rNorm = 0.26 + Math.random() * 0.6;
      const isStreamer = i >= 55; // ~55 orbit inside the 5 corporate context bubbles, ~20 stream outward from YOU
      particles.push({
        angle: a,
        siloAngle: (Math.PI * 2 * (i % 11)) / 11 + Math.random() * 0.35,
        siloRNorm: 0.42 + Math.random() * 0.42,
        siloSpeed: (0.008 + Math.random() * 0.007) * (i % 2 === 0 ? 1 : -1),
        rNorm: rNorm,
        speed: (0.0022 + Math.random() * 0.0032) * (i % 2 === 0 ? 1 : -1),
        size: 1.5 + Math.random() * 2.0,
        targetIdx: i % 5, // 5 oligarch nodes (0..4)
        isStreamer: isStreamer,
        phase: Math.random() * Math.PI * 2,
        travel: Math.random(),
        travelSpeed: 0.005 + Math.random() * 0.005,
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
    const orbitR = minDim * (0.37 + siloFactor * 0.012);
    const shieldR = minDim * 0.215;
    const siloR = minDim * 0.138;
    nodePositions = NODES.map((n, idx) => {
      const wobble = reducedMotion ? 0 : Math.sin(t * 0.9 + idx * 1.15) * (3.5 * (1 - siloFactor * 0.4));
      const rad = (n.angleDeg * Math.PI) / 180;
      const r = orbitR + (n.isAnchor ? -minDim * 0.015 : wobble);
      return {
        node: n,
        x: cx + Math.cos(rad) * r,
        y: cy + Math.sin(rad) * r
      };
    });
    return { cx, cy, minDim, orbitR, shieldR, siloR };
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
    if (siloFactor < 0.5) {
      bg.addColorStop(0, "rgba(26, 107, 82, " + (0.28 * (1 - siloFactor)).toFixed(3) + ")");
      bg.addColorStop(0.5, "rgba(14, 34, 28, 0.55)");
      bg.addColorStop(1, "rgba(11, 18, 16, 0)");
    } else {
      bg.addColorStop(0, "rgba(220, 96, 62, " + (0.14 * siloFactor).toFixed(3) + ")");
      bg.addColorStop(0.55, "rgba(30, 20, 18, 0.48)");
      bg.addColorStop(1, "rgba(11, 18, 16, 0)");
    }
    ctx.fillStyle = bg;
    ctx.fillRect(0, 0, width, height);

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
    ctx.strokeStyle =
      siloFactor < 0.5 ? "rgba(126, 214, 178, 0.14)" : "rgba(232, 121, 92, 0.1)";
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

    // Inner Zero-Knowledge Shield (solid & luminous in Sovereign mode, fades out in Captive mode)
    const shieldAlpha = Math.max(0, 1 - siloFactor * 1.15);
    if (shieldAlpha > 0.02) {
      ctx.save();
      ctx.globalAlpha = shieldAlpha;
      const breath = reducedMotion ? 0 : Math.sin(t * 1.4) * 3;
      const r = shieldR + breath;

      const glow = ctx.createRadialGradient(cx, cy, r * 0.25, cx, cy, r * 1.18);
      glow.addColorStop(0, "rgba(52, 211, 153, 0.22)");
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
      ctx.restore();
    }
  }

  // Draws 5 walled-off, independent context bubbles — one around each Big Tech AI
  function drawCaptiveSilos(siloR) {
    if (siloFactor <= 0.02) return;
    nodePositions.forEach((pos, idx) => {
      const n = pos.node;
      if (n.isAnchor) return;
      const r = siloR * (0.28 + 0.72 * siloFactor);
      const pulse = reducedMotion ? 0 : Math.sin(t * 1.5 + idx * 1.1) * 1.8 * siloFactor;
      const effR = r + pulse;

      ctx.save();
      ctx.globalAlpha = siloFactor;

      // Soft tinted fill inside each isolated silo
      const fill = ctx.createRadialGradient(pos.x, pos.y, effR * 0.1, pos.x, pos.y, effR);
      fill.addColorStop(0, "rgba(" + n.siloRgb + ", 0.24)");
      fill.addColorStop(0.75, "rgba(" + n.siloRgb + ", 0.09)");
      fill.addColorStop(1, "rgba(" + n.siloRgb + ", 0.03)");
      ctx.fillStyle = fill;
      ctx.beginPath();
      ctx.arc(pos.x, pos.y, effR, 0, Math.PI * 2);
      ctx.fill();

      // Solid walled-off boundary
      ctx.beginPath();
      ctx.arc(pos.x, pos.y, effR, 0, Math.PI * 2);
      ctx.strokeStyle = "rgba(" + n.siloRgb + ", 0.52)";
      ctx.lineWidth = 1.5;
      ctx.stroke();

      // Subtle dashed inner wall reinforcing "no sharing between silos"
      ctx.beginPath();
      ctx.arc(pos.x, pos.y, effR - 5, 0, Math.PI * 2);
      ctx.setLineDash([3, 5]);
      ctx.strokeStyle = "rgba(" + n.siloRgb + ", 0.26)";
      ctx.lineWidth = 1;
      ctx.stroke();
      ctx.setLineDash([]);

      // Micro-label below node pill: "Context A" .. "Context E"
      const badgeText = (labels.siloPrefix || DEFAULT_LABELS.siloPrefix) + " " + n.siloId;
      ctx.font = "700 9px ui-monospace, SFMono-Regular, Menlo, Monaco, monospace";
      const bw = Math.max(54, badgeText.length * 5.8 + 14);
      const bh = 15;
      const bx = pos.x - bw / 2;
      const by = pos.y + 22;
      drawRoundedRect(bx, by, bw, bh, 999);
      ctx.fillStyle = "rgba(18, 18, 18, 0.88)";
      ctx.fill();
      ctx.strokeStyle = "rgba(" + n.siloRgb + ", 0.6)";
      ctx.lineWidth = 1;
      ctx.stroke();

      ctx.textAlign = "center";
      ctx.textBaseline = "middle";
      ctx.fillStyle = "rgba(255, 240, 230, 0.92)";
      ctx.fillText(badgeText, pos.x, by + bh / 2 + 0.5);

      ctx.restore();
    });
  }

  function drawTethers(cx, cy, shieldR, siloR) {
    nodePositions.forEach((pos, idx) => {
      const n = pos.node;
      const connected = nodeStates[n.id] && nodeStates[n.id].connected;
      const dx = pos.x - cx;
      const dy = pos.y - cy;
      const dist = Math.hypot(dx, dy) || 1;
      const ux = dx / dist;
      const uy = dy / dist;
      const startX = cx + ux * (shieldR + 4);
      const startY = cy + uy * (shieldR + 4);

      ctx.save();
      if (n.isAnchor) {
        ctx.globalAlpha = Math.max(0.18, 1 - siloFactor * 0.82);
        ctx.beginPath();
        ctx.moveTo(cx + ux * (shieldR * 0.85), cy + uy * (shieldR * 0.85));
        ctx.lineTo(pos.x, pos.y);
        ctx.strokeStyle = "rgba(110, 231, 183, 0.68)";
        ctx.lineWidth = 2.2;
        ctx.stroke();

        if (!reducedMotion && siloFactor < 0.35) {
          const p = (t * 0.45) % 1;
          const px = pos.x - (pos.x - startX) * p;
          const py = pos.y - (pos.y - startY) * p;
          ctx.beginPath();
          ctx.arc(px, py, 3, 0, Math.PI * 2);
          ctx.fillStyle = "#6ee7b7";
          ctx.fill();
        }
      } else if (siloFactor > 0.35) {
        // Directional extraction lines from YOU (center) outward into each AI's separate context bubble
        const youR = shieldR * 0.36;
        const fromX = cx + ux * youR;
        const fromY = cy + uy * youR;
        const toX = pos.x - ux * (siloR * siloFactor + 3);
        const toY = pos.y - uy * (siloR * siloFactor + 3);

        ctx.globalAlpha = Math.min(1, (siloFactor - 0.2) * 1.25);
        ctx.beginPath();
        ctx.moveTo(fromX, fromY);
        ctx.lineTo(toX, toY);
        ctx.setLineDash([4, 5]);
        ctx.lineDashOffset = reducedMotion ? 0 : -t * 16;
        ctx.strokeStyle = "rgba(" + n.siloRgb + ", 0.56)";
        ctx.lineWidth = 1.4;
        ctx.stroke();
        ctx.setLineDash([]);

        // Small arrowhead pointing INTO the AI's context bubble
        const headLen = 6;
        const ang = Math.atan2(uy, ux);
        ctx.beginPath();
        ctx.moveTo(toX, toY);
        ctx.lineTo(toX - headLen * Math.cos(ang - 0.5), toY - headLen * Math.sin(ang - 0.5));
        ctx.lineTo(toX - headLen * Math.cos(ang + 0.5), toY - headLen * Math.sin(ang + 0.5));
        ctx.closePath();
        ctx.fillStyle = "rgba(" + n.siloRgb + ", 0.78)";
        ctx.fill();
      } else if (connected) {
        ctx.globalAlpha = 1 - siloFactor;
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
        ctx.globalAlpha = 1 - siloFactor;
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

  function drawParticles(cx, cy, shieldR, siloR) {
    particles.forEach((pt) => {
      if (!reducedMotion) {
        pt.angle += pt.speed;
        pt.siloAngle += pt.siloSpeed;
        pt.travel = (pt.travel + pt.travelSpeed) % 1;
      }

      const localR =
        shieldR * 0.84 * pt.rNorm + (reducedMotion ? 0 : Math.sin(t * 1.3 + pt.phase) * 2.5);
      const sovX = cx + Math.cos(pt.angle) * localR;
      const sovY = cy + Math.sin(pt.angle) * localR;

      const target = nodePositions[pt.targetIdx];
      let capX = sovX;
      let capY = sovY;
      let capRgb = "249, 115, 22";
      if (target) {
        capRgb = target.node.siloRgb;
        if (pt.isStreamer) {
          // Continuously flowing from YOU (center) outward into the 5 separate AI context bubbles
          const dx = target.x - cx;
          const dy = target.y - cy;
          const p = 0.24 + pt.travel * 0.62;
          capX = cx + dx * p;
          capY = cy + dy * p;
        } else {
          // Trapped orbiting inside that specific AI's walled-off context bubble
          const sr = siloR * pt.siloRNorm;
          capX = target.x + Math.cos(pt.siloAngle) * sr;
          capY = target.y + Math.sin(pt.siloAngle) * sr;
        }
      }

      const tx = sovX + (capX - sovX) * siloFactor;
      const ty = sovY + (capY - sovY) * siloFactor;
      const ease = reducedMotion ? 1 : 0.12;
      pt.x += (tx - pt.x) * ease;
      pt.y += (ty - pt.y) * ease;

      ctx.beginPath();
      ctx.arc(pt.x, pt.y, pt.size, 0, Math.PI * 2);
      if (siloFactor > 0.5) {
        ctx.fillStyle = "rgba(" + capRgb + ", " + (pt.isStreamer ? 0.82 : 0.72) + ")";
      } else {
        ctx.fillStyle = "rgba(167, 243, 208, 0.84)";
      }
      ctx.fill();
    });
  }

  function drawPersonAvatar(cx, cy, r) {
    ctx.save();
    // Exposed subtle warm ring around YOU
    ctx.beginPath();
    ctx.arc(cx, cy, r, 0, Math.PI * 2);
    ctx.fillStyle = "rgba(22, 20, 19, 0.9)";
    ctx.fill();
    ctx.strokeStyle = "rgba(248, 224, 210, 0.42)";
    ctx.setLineDash([4, 4]);
    ctx.lineWidth = 1.4;
    ctx.stroke();
    ctx.setLineDash([]);

    // Minimal geometric human silhouette (head + shoulders)
    ctx.fillStyle = "#f4efe8";
    ctx.beginPath();
    ctx.arc(cx, cy - r * 0.34, r * 0.18, 0, Math.PI * 2);
    ctx.fill();

    ctx.beginPath();
    ctx.arc(cx, cy + r * 0.14, r * 0.3, Math.PI, 0, false);
    ctx.closePath();
    ctx.fill();

    // Label: "YOU" + "5 separate contexts"
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.font = "800 10.5px ui-monospace, SFMono-Regular, Menlo, Monaco, monospace";
    ctx.fillStyle = "#fff5ee";
    ctx.fillText(labels.personTitle || DEFAULT_LABELS.personTitle, cx, cy + r * 0.38);

    ctx.font = "600 9px -apple-system, BlinkMacSystemFont, 'Inter', sans-serif";
    ctx.fillStyle = "rgba(253, 186, 116, 0.92)";
    ctx.fillText(labels.personSubCaptive || DEFAULT_LABELS.personSubCaptive, cx, cy + r + 13);
    ctx.restore();
  }

  function drawCenterCore(cx, cy, shieldR) {
    if (siloFactor > 0.52) {
      drawPersonAvatar(cx, cy, shieldR * 0.37);
      return;
    }

    ctx.save();
    ctx.globalAlpha = Math.max(0.25, 1 - siloFactor * 1.4);
    ctx.beginPath();
    ctx.arc(cx, cy, shieldR * 0.54, 0, Math.PI * 2);
    ctx.fillStyle = "rgba(10, 26, 21, 0.88)";
    ctx.fill();
    ctx.strokeStyle = "rgba(110, 231, 183, 0.48)";
    ctx.lineWidth = 1.25;
    ctx.stroke();

    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.font = "700 11px ui-monospace, SFMono-Regular, Menlo, Monaco, monospace";
    ctx.fillStyle = "#ecfdf5";
    ctx.fillText(labels.coreTitle || DEFAULT_LABELS.coreTitle, cx, cy - 5);

    ctx.font = "500 9.5px -apple-system, BlinkMacSystemFont, 'Inter', sans-serif";
    ctx.fillStyle = "rgba(167, 243, 208, 0.78)";
    ctx.fillText("bitXu Core · 100%", cx, cy + 10);

    const tags = labels.orbitTags || DEFAULT_LABELS.orbitTags;
    ctx.font = "600 9.5px ui-monospace, SFMono-Regular, Menlo, Monaco, monospace";
    tags.forEach((tag, i) => {
      const a = (Math.PI * 2 * i) / tags.length + (reducedMotion ? 0.35 : t * 0.14);
      const tr = shieldR * 0.78;
      const x = cx + Math.cos(a) * tr;
      const y = cy + Math.sin(a) * tr;
      ctx.fillStyle = "rgba(209, 250, 229, 0.74)";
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

      const pillW = Math.max(88, Math.max(n.brand.length, subText.length) * 6.5 + 24);
      const pillH = 36;
      const px = pos.x - pillW / 2;
      const py = pos.y - pillH / 2;

      ctx.save();
      if (n.isAnchor && siloFactor > 0.1) {
        ctx.globalAlpha = Math.max(0.24, 1 - siloFactor * 0.76);
      }

      drawRoundedRect(px, py, pillW, pillH, 10);

      if (n.isAnchor) {
        ctx.fillStyle = "rgba(18, 56, 44, 0.96)";
        ctx.strokeStyle = "rgba(110, 231, 183, 0.85)";
        ctx.lineWidth = isHovered ? 2.2 : 1.6;
      } else if (siloFactor > 0.4) {
        ctx.fillStyle = "rgba(22, 18, 17, 0.94)";
        ctx.strokeStyle = isHovered
          ? "rgba(" + n.siloRgb + ", 1)"
          : "rgba(" + n.siloRgb + ", 0.82)";
        ctx.lineWidth = isHovered ? 2 : 1.5;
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

      ctx.beginPath();
      ctx.arc(px + 10.5, pos.y, 3, 0, Math.PI * 2);
      if (n.isAnchor) {
        ctx.fillStyle = "#34d399";
      } else if (siloFactor > 0.4) {
        ctx.fillStyle = "rgb(" + n.siloRgb + ")";
      } else {
        ctx.fillStyle = connected ? "#6ee7b7" : "rgba(160, 178, 170, 0.45)";
      }
      ctx.fill();

      ctx.textAlign = "left";
      ctx.textBaseline = "middle";
      ctx.font = "700 10.5px -apple-system, BlinkMacSystemFont, 'Inter', sans-serif";
      ctx.fillStyle = n.isAnchor || connected || siloFactor > 0.4 ? "#f4f7f5" : "rgba(210, 220, 215, 0.58)";
      ctx.fillText(n.brand, px + 19, pos.y - 6);

      ctx.font = "500 9px ui-monospace, SFMono-Regular, Menlo, Monaco, monospace";
      ctx.fillStyle =
        n.isAnchor
          ? "rgba(110, 231, 183, 0.88)"
          : siloFactor > 0.4
          ? "rgba(255, 224, 204, 0.85)"
          : connected
          ? "rgba(167, 243, 208, 0.78)"
          : "rgba(160, 178, 170, 0.44)";
      ctx.fillText(subText, px + 19, pos.y + 7);
      ctx.restore();
    });
  }

  function renderFrame() {
    if (!ctx) return;
    if (!reducedMotion) t += 0.016;
    const targetSilo = mode === "captive" ? 1 : 0;
    siloFactor += (targetSilo - siloFactor) * (reducedMotion ? 1 : 0.09);

    const layout = computeLayout();
    drawBackground(layout.cx, layout.cy, layout.minDim);
    drawRings(layout.cx, layout.cy, layout.orbitR, layout.shieldR);
    drawCaptiveSilos(layout.siloR);
    drawTethers(layout.cx, layout.cy, layout.shieldR, layout.siloR);
    drawParticles(layout.cx, layout.cy, layout.shieldR, layout.siloR);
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
      if (Math.abs(x - pos.x) <= 58 && Math.abs(y - pos.y) <= 28) {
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
      addPulse(mode === "sovereign" ? "#34d399" : "#f97316");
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
