(function () {
  const LANG_OPTIONS = [
    { code: "en", short: "EN", native: "English" },
    { code: "zh", short: "中文", native: "中文" },
    { code: "hi", short: "हिन्दी", native: "हिन्दी" },
    { code: "es", short: "ES", native: "Español" },
    { code: "fr", short: "FR", native: "Français" },
    { code: "pt", short: "PT", native: "Português" },
    { code: "de", short: "DE", native: "Deutsch" },
    { code: "ca", short: "CA", native: "Català" }
  ];

  const I18N = {
    en: {
      docTitle: "bitXu.com — Own Your Context. Own Your Data. Own Your Value.",
      langAria: "Language",
      navManifesto: "Why bitXu",
      navAudiences: "For Who",
      navRoadmap: "Roadmap",
      navPricing: "Pricing",
      navMarketplace: "Marketplace",
      navOnboarding: "Start Free",
      navOss: "Open Source",
      eyebrow: "Sovereign Context Infrastructure · Home, VPS or EU Cloud",
      h1: "Create your context. Control your data. Own your value.",
      heroSub: "Enjoy every advantage of the cloud without paying the toll of control. bitXu turns Big Tech AI and cloud suites into interchangeable tools — while your documents, memories, data models, and AI context stay 100% yours.",
      ctaPrimary: "Start free (2 GB)",
      ctaSecondary: "Read the manifesto",
      heroPill1: "0% tracking · 0% ad profiling",
      heroPill2: "2 GB free · No credit card",
      heroPill3: "EU storage · Downloadable ELv2",
      fxSovereign: "Sovereign (bitXu)",
      fxCaptive: "Captive (Big Tech)",
      fxUnplug: "Unplug oligarchs",
      fxSwap: "Swap AI model",
      fxHint: "Click any node to toggle access",
      fxCoreTitle: "YOUR CONTEXT",
      fxLivingRoom: "Living Room",
      fxOrbitTags: ["Docs", "Data", "Memory", "Vault"],
      fxPersonTitle: "YOU",
      fxPersonSubCaptive: "5 separate contexts",
      fxSiloPrefix: "Context",
      fxStatusSov: "100% Owned · {n} tool(s) attached",
      fxStatusSovZero: "100% Owned · Air-gapped",
      fxStatusCap: "5 separate contexts about you",
      manEyebrow: "The platform they don't want you to have",
      manTitle: "Reclaim ownership from the techno-oligarchs.",
      manLead: "Today, Zuckerberg, Page, Musk, Altman, and Amodei offer convenient tools with a hidden price: they capture your context, train on your life, monetize your data, and control your value. bitXu flips the relationship. Your context lives in your Sovereign Core — their platforms become disposable, interchangeable utilities.",
      manPillNote: "→ Just interchangeable tools",
      manC1H: "What bitXu is for",
      manC1P: "An always-on Sovereign Context Space holding your files, emails, passwords, custom data models, and AI agent memory — accessible from any device, anywhere, without surrendering ownership.",
      manC2H: "Cloud advantages, zero control toll",
      manC2P: "Get 24/7 availability, mobile sync, encrypted EU storage, and one-click apps without per-seat lock-in, silent price hikes, or ad-driven profiling.",
      manC3H: "You are in command",
      manC3P: "Start on our free 2 GB tier, scale with dedicated Hetzner EU boxes, or download the ELv2 code and run a Bitxu in your living room or on your own VPS anytime.",
      whyEyebrow: "Why it's free · Why it's different",
      whyTitle: "Free so you can try it — built to make the cloud secondary",
      whyLead: "Unlike clouds that give you crumbs to trap your files, bitXu gives you effortless S3 backups if you want convenience, lets you self-install on your own server if you know how, preserves your context when you swap LLMs or agent harnesses, and lets a Plug & Play local server survive any disconnection.",
      audEyebrow: "Built for every scale",
      audTitle: "One sovereign foundation for home, work, and business",
      audLead: "Whether you protect family photos, independent research, or an entire company, you own the infrastructure and stop paying rent for your own intelligence.",
      roadEyebrow: "What we are preparing next",
      roadTitle: "Low-cost business servers and outage resilience",
      roadLead: "Sovereignty means more than privacy — it means your life and business keep running even when prices spike, accounts close, or networks go dark.",
      obEyebrow: "Sign-up & Onboarding · 4 clear steps",
      obTitle: "What world you enter when you join bitXu.com",
      obLead: "Sovereignty shouldn't be buried in legal footnotes: before creating your space you know exactly what you own, what's free, and how to take it home anytime.",
      obSteps: ["The Pact", "Space & Path", "What You Turn On", "Space Ready"],
      obS1Title: "1. The 3 rules of Bitxu: Context Sovereignty",
      obS1Sub: "AI models will keep changing every few months, yet your context — documents, data models, and agent memory — stays yours forever.",
      obP1Tag: "True ownership",
      obP1H: "Context Sovereignty",
      obP1P: "An always-on space holding your documents, custom data models, and AI agent memory. Zero tracking and zero training on external models.",
      obP2Tag: "Self-hostable",
      obP2H: "Downloadable code (ELv2)",
      obP2P: "Whenever you want to install a Bitxu in your living room or on your own VPS, download and self-host it for free without depending on us.",
      obP3Tag: "Honest from day 1",
      obP3H: "Free 2 GB tier, no card needed",
      obP3P: "Start today on our EU server with 2 GB free. Scale later with a dedicated Hetzner box (1, 5, 10 or 20 TB) auto-provisioned after payment — or pair a Bitxu in your living room and stay free.",
      obEmailLbl: "Your email",
      obEmailPlaceholder: "you@domain.com",
      obSlugLbl: "Your context space name",
      obSlugPlaceholder: "my-home",
      obSlugPreviewPrefix: "Your space will live at:",
      obLicenseNote: "License transparency: Bitxu core is released under Elastic License 2.0 (ELv2, source-available). You may download, modify, and self-host it free for personal or internal company use; only reselling it as a managed third-party SaaS is restricted.",
      obErrEmail: "Enter a valid email address to continue.",
      obErrSlug: "Pick a space name between 3 and 32 characters (letters, numbers, or hyphens).",
      obNext: "Next step →",
      obBack: "← Back",
      obFinish: "Create my Sovereign Space →",
      obCreating: "Provisioning space…",
      obS2Title: "2. Your space and growth paths",
      obS2Sub: "Start free with 2 GB, order a dedicated EU Hetzner box (1, 5, 10 or 20 TB with unlimited traffic, provisioned after payment), or self-host when you install a Bitxu in your living room / VPS.",
      obQuotaHead: "Free tier included: 2 GB always-on context space",
      obQuotaBadge: "€0/mo · No card",
      obQuotaMeta: "Our server runs compute, database, and MCP memory. Paid plans auto-provision your own dedicated Hetzner box (Germany/Finland, 100% EU) strictly after Stripe confirms payment.",
      obPathFreeChip: "Recommended start",
      obPathFreeH: "Free Tier · Context",
      obPathFreePrice: "€0/mo",
      obPathFreeP: "2 GB always-on and 10 GB/mo egress included. Ideal to try Bitxu or act as a free bridge when you install a Bitxu in your living room.",
      obPathCloudChip: "Hetzner Storage Box · Backup only",
      obPathCloudH: "External Backup S3 (5 / 10 / 20 TB)",
      obPathCloudPrice: "From €24/mo (5 TB)",
      obPathCloudP: "1:1 Hetzner Storage Box (BX21/BX31/BX41) with S3 layer. External backups only: live apps stay online even if canceled. Pre-billed day 25 (5-day grace).",
      obPathSelfChip: "€0 license",
      obPathSelfH: "Self-Hosted (Home / VPS)",
      obPathSelfPrice: "€0 / your disk",
      obPathSelfP: "Download Bitxu to install a Bitxu in your living room or on your own VPS. Unlimited local storage, federable with the free tier.",
      obPlanSelectLbl: "Pick your Hetzner Storage Box backup capacity (5 / 10 / 20 TB, auto-provisioned via API after Stripe payment):",
      obS3EuNote: "Backup-only S3 · fsn1 (DE) or hel1 (FI) · Unlimited traffic (fair use) · 100 sub-accounts · RAID + checksums (single EU host) · Pre-billed day 25 with 5-day grace.",
      obSelfhostH: "Sovereign deploy in 1 command",
      obSelfhostP: "Run the exact same control plane when you install a Bitxu in your living room or on a custom VPS. Pair it anytime with your free 2 GB context bridge.",
      obGithubBtn: "Download source on GitHub (bitxu-com)",
      obS3Title: "3. What you turn off and turn on today",
      obS3Sub: "Check the Big Tech services you want to replace. We recommend the matching Bitxu Pack and show all 4 Residency Modes.",
      obRecPackLbl: "Recommended Bitxu Pack",
      obRecSpaceLbl: "Estimated space",
      obRecSaveLbl: "Est. savings vs Big Tech",
      obResTitle: "You decide where every dataset lives (Residency Modes)",
      obResSub: "Change any app's residency mode anytime without losing data.",
      obS4Badge: "Space ready",
      obModeLive: "Provisioned via API (Pay-First · Hetzner EU)",
      obModePreview: "Local preview (API unreachable from this browser)",
      obS4Title: "4. Your Sovereign Context Space is ready",
      obS4Sub: "Save your Zero-Knowledge recovery key before moving on: generated strictly inside your browser and never sent anywhere.",
      obSumSpaceLbl: "Your space & quota",
      obSumQuotaFmt: "{used} / {total} GB · Included egress: {egress} GB/mo",
      obSumQuotaUnlimitedFmt: "{used} / {total} · Unlimited traffic (Hetzner EU)",
      obZkLbl: "Zero-Knowledge key (local)",
      obZkChip: "Never leaves browser",
      obZkWarn: "Generated via CSPRNG on your device. Bitxu cannot read your backups or recover this key if lost.",
      obZkCopy: "Copy key",
      obZkCopied: "Key copied ✓",
      obZkDownload: "Download .txt",
      obUpgradeBtn: "Subscribe / Upgrade backup (Stripe)",
      obUpgradeFreeNote: "You are on the Free Trial (2 GB local). Add external S3 backup storage anytime: 5 TB (€24), 10 TB (€45), or 20 TB (€89) — Hetzner Storage Box 1:1.",
      obCheckoutCanceled: "Stripe Checkout canceled. No Hetzner Storage Box was ordered (zero risk).",
      obCheckoutSuccess: "Stripe payment confirmed! Provisioning your Hetzner Storage Box backup target…",
      obPortalReturned: "Returned from Stripe Portal. Subscription status refreshed.",
      obPortalSandbox: "Stripe Portal ready (preview mode): manage cards, tax IDs, and cancellation once live Stripe is linked.",
      obGraceAlertFmt: "Payment pending — 5-day grace period until {deadline}. Update your card in Stripe Portal. Your live Bitxu apps remain 100% online.",
      obNextChargeLbl: "Next charge (day 25):",
      obNoInvoices: "No invoices yet. Invoices appear automatically after Stripe payment.",
      obViewStripeBtn: "View / Pay on Stripe",
      obDownloadPdfBtn: "Download PDF",
      obInvoicesTitle: "Invoices (PDF download)",
      obRefreshBillingBtn: "Refresh status & invoices",
      obBillingRoleNote: "Backup-only S3 (zero downtime for live apps if unpaid/canceled). Pre-billed on day 25; 5-day grace before automatic Hetzner deletion.",
      obBillingTitle: "Subscription, Day-25 Pre-Billing & Invoices",
      obPortalBtn: "Manage card & plan (Stripe Portal)",
      obLocationLbl: "EU Datacenter location (Hetzner):",
      obUpgradePending: "Creating Stripe Checkout session…",
      obUpgradeSandbox: "Checkout session ready (preview mode): {plan} ({price}/mo). Box provisions automatically after payment.",
      obDoneDownloadBtn: "Download & install on my server",
      obRestartBtn: "Start over",
      obCheckTitle: "First 3 steps (< 5 min)",
      obCheck1: "Store your Zero-Knowledge key safely outside the browser.",
      obCheck2: "Upload your first document or note to your Sovereign Context Space.",
      obCheck3: "Connect your Sovereign Agent via MCP or federate a Bitxu in your living room.",
      pricingEyebrow: "Transparent, linear EU pricing",
      pricingTitle: "1:1 Hetzner Storage Box backup pricing — 5 / 10 / 20 TB only",
      pricingLead: "Try Bitxu free (2 GB). Pay strictly for external S3 backup storage when you need it — no bundles, no seat fees. Exact Hetzner BX21/BX31/BX41 resale with day-25 pre-billing and 5-day grace zero-risk cancellation.",
      pricingCta: "Select plan",
      pricingFreeCta: "Start free",
      pricingCustomCta: "Plan custom cluster",
      pricingPerMo: "/mo",
      pricingSelfhostNote: "Prefer zero monthly fees? Download Bitxu (ELv2, source-available) and install a Bitxu in your living room or on your own VPS: €0 license, federable with your free 2 GB tier.",
      calcTitle: "Pay only for backup storage — 5 / 10 / 20 TB S3",
      calcSubtitle: "No bundles or extra seat nodes. Compares per-user Big Tech suites against 1:1 Hetzner Storage Box backup capacity (5, 10, 20 TB or stacked 20 TB boxes).",
      calcLabel: "Estimated users",
      calcGbLabel: "Estimated consumption per user",
      calcBtTitle: "Big Tech Cloud",
      calcBtNote: "Fixed €20/user/mo (office, email, drive & passwords; billed per seat).",
      calcBxTitle: "bitXu Backup S3 (Hetzner Storage Box)",
      calcSaveTitle: "Estimated Savings with bitXu Cloud",
      calcPerUserSuffix: "/user/mo (est.)",
      calcBtPerUserSuffix: "/user/mo",
      calcTotalPrefix: "Total:",
      calcBtTotalPrefix: "Total seats:",
      calcSavedSuffix: "saved",
      calcGbNeededLbl: "Total estimated consumption",
      calcGbAvailLbl: "Dedicated storage provisioned",
      calcGbFreeLbl: "Free space remaining",
      calcSharedComputeLbl: "Backup-only S3 (0 € extra compute/seat fee)",
      calcTeamNodeLbl: "Backup-only S3 (0 € extra compute/seat fee)",
      calcUsablePerUserLbl: "usable per user",
      calcUsedLbl: "used",
      calcBoxSuffix: "box(es)",
      calcDisclaimer: "Honest scope — external S3 backup capacity only (no bundles, no per-seat fees). Uses exact Hetzner Storage Box BX21 (5 TB €24), BX31 (10 TB €45), BX41 (20 TB €89) — stacked linearly above 20 TB. Self-hosted Bitxu software stays free (ELv2).",
      packsTitle: "3 Sovereignty Packs in one click",
      packsLead: "Every Pack checks aggregate CPU, RAM, storage, and profile constraints before installation.",
      topoTitle: "One control plane. Three independent topologies.",
      topoHome: "Home Only (*.bitxu.home)",
      topoVps: "Own VPS Only (*.company.com)",
      topoHybrid: "Federated Hybrid (Home ↔ VPS / Anywhere)",
      replTitle: "What you turn off vs. what you turn on",
      replLead: "Real Open Source engines packaged as isolated Bitxu Modules with unified SSO.",
      replThArea: "Domain",
      replThOss: "Open Source Engine",
      compTitle: "Big Tech Cloud vs. bitXu Ecosystem",
      compThDim: "Dimension",
      compThBt: "Traditional Cloud (Big Tech)",
      compThBx: "bitXu Ecosystem",
      compRows: [
        ["Data ownership", "Rented and subject to price hikes", "100% yours on your hardware, VPS, or encrypted EU box"],
        ["Privacy", "Continuous scanning for profiling and ads", "Zero trackers. Internal DNS + TLS + Zero-Knowledge encryption"],
        ["Artificial Intelligence", "Captive memory; chats train vendor models", "0-retention providers + your own MCP memory"],
        ["Scalability", "Increasing per-seat monthly subscriptions", "Free 2 GB trial + 1:1 Hetzner 5/10/20 TB backup boxes (€4.45–€4.80/TB)"],
        ["Outage resilience", "Dead when the cloud or fiber goes down", "Local-first Bitxu + federated Anywhere (*.is.bitxu.com)"]
      ],
      techTitle: "Under the hood (open architecture)",
      techH1: "Target-Agnostic Architecture",
      techP1: "Rust control plane (bitxu-ctl), lightweight K3s orchestration, pre-upgrade Hardware Gate, Single-Writer Sync Log per master_instance_id, EU Hetzner Storage Boxes & SigV4 S3 with hard quotas, and LLDAP+OIDC / Authentik profiles.",
      techH2: "1-command VPS bootstrap",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain company.com --pack pack-pime",
      footer: "bitXu.com — Create your context. Control your data. Own your value.",
      decimalSep: ".",
      moUnit: "€/mo",
      yrUnit: "€/yr",
      savedFmt: "€{amount}/mo",
      mpEyebrow: "Hardware & Software Marketplace · Coming Soon",
      mpTitle: "Plug-in local servers and certified software cards",
      mpLead: "Recurring services (like 5/10/20 TB Hetzner S3 backups) stay separate from hardware. Here you will buy your base local server and pre-configured cards from bitXu and third-party software makers — slide a card in and disconnect.",
      mpLayerServices: "Layer 1 · Recurring services: 5/10/20 TB Hetzner S3 backups",
      mpLayerHardware: "Layer 2 · Hardware + Software Cards: Coming Soon",
      mpFilterAll: "All (8)",
      mpFilterServer: "Local Server",
      mpFilterStorage: "Photos & S3 Storage",
      mpFilterMedia: "Movies & Music",
      mpFilterBusiness: "Business & SMB",
      mpFilterAi: "Local AI",
      mpComingSoon: "Coming Soon",
      mpReplacesLbl: "Replaces:",
      mpHardwareLbl: "Hardware profile",
      mpMakerOfficial: "bitXu Hardware",
      mpMakerThirdParty: "Third-Party Maker",
      mpCardBtn: "Coming Soon · Preview only",
      mpPartnerBadge: "For Software Makers · Coming Soon",
      mpPartnerTitle: "Sell your software pre-integrated inside a local Bitxu server",
      mpPartnerDesc: "Invoicing, payroll, clinics, media, or AI — no PCB design and no inventory risk. Package your Bitxu Module onto a certified hardware profile and let users plug it straight into their server.",
      mpStep1: "Publish your bitxu-module.json targeting a certified profile (Storage, SMB, Media, or AI/NPU).",
      mpStep2: "EU hardware assemblers build and flash to order (CE compliance & hardware warranty handled).",
      mpStep3: "Automatic split via Stripe Connect: hardware assembler + software maker + Bitxu fee.",
      mpPartnerNote: "Zero lock-in promise: even if a vendor stops operating, customers keep the physical hardware running open Bitxu OS."
    },
    zh: {
      docTitle: "bitXu.com — 掌控你的上下文、数据与价值",
      langAria: "语言",
      navManifesto: "为何选择 bitXu",
      navAudiences: "适用人群",
      navRoadmap: "路线图",
      navPricing: "价格",
      navMarketplace: "硬件市场",
      navOnboarding: "免费开始",
      navOss: "开源替代",
      eyebrow: "主权上下文基础设施 · 家庭、VPS 或欧盟云",
      h1: "创建你的上下文。掌控你的数据。拥有你的价值。",
      heroSub: "享受云端全部便利，无需交出控制权作为代价。bitXu 将科技巨头的 AI 与云工具变成可随时替换的普通配件——你的文档、记忆、数据模型与 AI 上下文始终 100% 归你所有。",
      ctaPrimary: "免费开始 (2 GB)",
      ctaSecondary: "阅读主权宣言",
      heroPill1: "0 追踪 · 0 广告画像",
      heroPill2: "免费 2 GB · 无需信用卡",
      heroPill3: "欧盟存储 · ELv2 可下载部署",
      fxSovereign: "主权模式 (bitXu)",
      fxCaptive: "受控模式 (科技巨头)",
      fxUnplug: "断开巨头连接",
      fxSwap: "切换 AI 模型",
      fxHint: "点击任意节点切换访问权限",
      fxCoreTitle: "你的上下文",
      fxLivingRoom: "客厅节点",
      fxOrbitTags: ["文档", "数据", "记忆", "密码"],
      fxPersonTitle: "你",
      fxPersonSubCaptive: "5 个割裂的上下文",
      fxSiloPrefix: "上下文",
      fxStatusSov: "100% 归你 · 已接入 {n} 个工具",
      fxStatusSovZero: "100% 归你 · 完全离线隔离",
      fxStatusCap: "5 个关于你的割裂上下文",
      manEyebrow: "他们最不希望你拥有的平台",
      manTitle: "从科技寡头手中夺回所有权。",
      manLead: "今天，扎克伯格（Zuckerberg）、佩奇（Page）、马斯克（Musk）、奥特曼（Altman）和阿莫代伊（Amodei）用便利的工具换取隐蔽代价：占领你的上下文、出售你的数据、用你的人生训练模型并控制你的价值。bitXu 彻底反转这种关系：上下文只属于你的主权核心，他们的平台只是可随时替换的工具。",
      manPillNote: "→ 仅仅是可替换的工具",
      manC1H: "bitXu 用来做什么",
      manC1P: "一个全天候在线的主权上下文空间，统一保存你的文件、邮件、密码、自定义数据模型与 AI 智能体记忆，随时随地访问且永不丧失所有权。",
      manC2H: "云端优势，零控制过路费",
      manC2P: "获得 24/7 可用性、多端同步、加密欧盟存储与一键应用，告别按人头锁定、静默涨价与广告画像。",
      manC3H: "一切由你做主",
      manC3P: "从 2 GB 免费空间开始，随时升级 Hetzner 欧盟独享存储箱，或下载 ELv2 源码在客厅安装一台 Bitxu 或部署在自己的 VPS 上。",
      whyEyebrow: "为何免费 · 有何不同",
      whyTitle: "免费只为让你零门槛体验——让云端退居为次要备份",
      whyLead: "与其他靠免费诱导并锁死文件的云不同：我们为你提供省心的 S3 备份，懂技术也可装在自己的服务器；无论更换 LLM 模型还是智能体框架 (Harness)，上下文始终在你服务器里；再配上一台即插即用的本地服务器，断网也能继续工作。",
      audEyebrow: "为每个尺度而生",
      audTitle: "一套主权底座，服务家庭、专业人士与企业",
      audLead: "无论你保护的是家庭照片、独立研究还是整家公司的核心资料，基础设施都归你掌控，不再为自己的智慧按月交租。",
      roadEyebrow: "我们正在筹备的能力",
      roadTitle: "低成本企业服务器与断网抗毁能力",
      roadLead: "真正的主权不止于隐私——即使巨头涨价、封号或发生断网，你的生活与生意依然能照常运转。",
      obEyebrow: "注册与引导 · 4 个清晰步骤",
      obTitle: "加入 bitXu.com 后你将进入怎样的世界",
      obLead: "主权不该藏在法律脚注里：在创建空间之前，你就清楚知道什么属于你、什么是免费的、以及如何随时带回家。",
      obSteps: ["主权契约", "空间与路径", "启用内容", "空间就绪"],
      obS1Title: "1. Bitxu 的 3 条原则：上下文主权",
      obS1Sub: "AI 模型每隔几个月就会更迭，但你的上下文——文档、数据模型与智能体记忆——永远属于你。",
      obP1Tag: "真正拥有",
      obP1H: "上下文主权",
      obP1P: "全天候在线的专属空间，存放你的文档、数据模型与 AI 记忆。零追踪，绝不用于训练外部模型。",
      obP2Tag: "可自托管",
      obP2H: "可下载源码 (ELv2)",
      obP2P: "随时可以在客厅安装 Bitxu 或部署在自己的 VPS 上，免费运行，无需依赖我们。",
      obP3Tag: "第一天起坦诚透明",
      obP3H: "免费 2 GB，无需信用卡",
      obP3P: "立即在欧盟服务器获得 2 GB 免费空间。需要更大容量时可选 Hetzner 独享箱（1/5/10/20 TB），付款后自动开通——或接入客厅 Bitxu 继续免费。",
      obEmailLbl: "你的邮箱",
      obEmailPlaceholder: "you@domain.com",
      obSlugLbl: "上下文空间名称",
      obSlugPlaceholder: "my-home",
      obSlugPreviewPrefix: "你的空间地址：",
      obLicenseNote: "许可证说明：Bitxu 核心以 Elastic License 2.0 (ELv2, source-available) 发布。个人或企业内部可免费下载、修改与自托管；仅限制将其作为第三方托管 SaaS 转售。",
      obErrEmail: "请输入有效的电子邮箱地址。",
      obErrSlug: "空间名称需为 3 至 32 位字母、数字或连字符。",
      obNext: "下一步 →",
      obBack: "← 返回",
      obFinish: "创建我的主权空间 →",
      obCreating: "正在开通空间…",
      obS2Title: "2. 你的空间与扩展路径",
      obS2Sub: "选择 2 GB 免费起步、订购 Hetzner 欧盟独享存储箱（1/5/10/20 TB 无限流量，先付后开），或在客厅安装 Bitxu / VPS 自托管。",
      obQuotaHead: "已含免费层：2 GB 全天候在线上下文空间",
      obQuotaBadge: "€0/月 · 无需信用卡",
      obQuotaMeta: "我们的服务器负责计算、数据库与 MCP 记忆。付费方案仅在 Stripe 确认收款后自动开通 Hetzner（德国/芬兰，100% 欧盟）独享存储箱。",
      obPathFreeChip: "推荐起步",
      obPathFreeH: "免费版 · 上下文",
      obPathFreePrice: "€0/月",
      obPathFreeP: "2 GB 永久在线 + 10 GB/月流量。适合体验或作为客厅 Bitxu 的免费桥接。",
      obPathCloudChip: "Hetzner Storage Box · 仅限备份",
      obPathCloudH: "外部备份 S3 (5 / 10 / 20 TB)",
      obPathCloudPrice: "€24/月起 (5 TB)",
      obPathCloudP: "1:1 转售 Hetzner BX21/BX31/BX41 并叠加 S3 层。仅作外部备份：即使停用，本地应用仍在线。每月 25 日预扣费（5 天宽限）。",
      obPathSelfChip: "€0 许可费",
      obPathSelfH: "自托管 (客厅 / VPS)",
      obPathSelfPrice: "€0 / 自有磁盘",
      obPathSelfP: "下载 Bitxu 安装在客厅或自有 VPS 上。本地容量不受限，可与免费层联邦同步。",
      obPlanSelectLbl: "选择 Hetzner Storage Box 备份容量（5 / 10 / 20 TB，Stripe 付款后自动开通）：",
      obS3EuNote: "仅限备份 S3 · fsn1 (DE) 或 hel1 (FI) · 无限流量 · 100 子账号 · RAID+校验和（单欧盟主机）· 25 日预扣费 + 5 天宽限。",
      obSelfhostH: "一条命令完成主权部署",
      obSelfhostP: "在客厅安装 Bitxu 或在 VPS 上运行完全相同的控制平面，随时与 2 GB 免费层联邦互联。",
      obGithubBtn: "前往 GitHub 下载源码 (bitxu-com)",
      obS3Title: "3. 今天你要关掉什么、开启什么？",
      obS3Sub: "勾选想替代的科技巨头服务，我们将自动推荐合适的套装并展示 4 种数据驻留模式。",
      obRecPackLbl: "推荐 Bitxu 套装",
      obRecSpaceLbl: "预计空间",
      obRecSaveLbl: "相对巨头预计省下",
      obResTitle: "每一份数据住在哪里由你决定（驻留模式）",
      obResSub: "随时切换任意应用的驻留模式，不会丢失数据。",
      obS4Badge: "空间已就绪",
      obModeLive: "已通过 API 开通（先付后开 · Hetzner 欧盟）",
      obModePreview: "本地预览模式（当前浏览器未连接后端 API）",
      obS4Title: "4. 你的主权上下文空间已就绪",
      obS4Sub: "请先保存零知识恢复密钥：它仅在浏览器本地生成，永不上传至任何服务器。",
      obSumSpaceLbl: "空间与配额",
      obSumQuotaFmt: "{used} / {total} GB · 含出站流量：{egress} GB/月",
      obSumQuotaUnlimitedFmt: "{used} / {total} · 无限流量 (Hetzner 欧盟)",
      obZkLbl: "零知识密钥（本地）",
      obZkChip: "永不离开浏览器",
      obZkWarn: "在你的设备上由 CSPRNG 生成。若丢失，Bitxu 无法读取你的备份或恢复此密钥。",
      obZkCopy: "复制密钥",
      obZkCopied: "已复制 ✓",
      obZkDownload: "下载 .txt",
      obUpgradeBtn: "订阅 / 升级备份 (Stripe)",
      obUpgradeFreeNote: "当前为免费试用 (2 GB 本地)。随时可订购 Hetzner 备份箱：5 TB (€24)、10 TB (€45) 或 20 TB (€89)。",
      obCheckoutCanceled: "已取消 Stripe 结账，未向 Hetzner 下单（零风险）。",
      obCheckoutSuccess: "Stripe 付款已确认！正在自动开通 Hetzner Storage Box 备份空间…",
      obPortalReturned: "已从 Stripe Portal 返回，状态已刷新。",
      obPortalSandbox: "Stripe Portal 已准备（预览模式）：接入正式 Stripe 后可自助管理银行卡、税号与取消。",
      obGraceAlertFmt: "付款待处理 — 5 天宽限期至 {deadline}。请在 Stripe Portal 更新支付方式。你的本地 Bitxu 应用仍 100% 在线。",
      obNextChargeLbl: "下次扣费（25日）：",
      obNoInvoices: "暂无发票。Stripe 扣款后会自动生成。",
      obViewStripeBtn: "在 Stripe 查看/支付",
      obDownloadPdfBtn: "下载 PDF",
      obInvoicesTitle: "账单发票 (下载 PDF)",
      obRefreshBillingBtn: "刷新状态与发票",
      obBillingRoleNote: "仅限外部备份 S3（停用不影响本地应用在线）。每月 25 日预扣费，失败享 5 天宽限后自动注销 Hetzner。",
      obBillingTitle: "订阅状态、25 日预扣费与账单发票",
      obPortalBtn: "管理银行卡与订阅 (Stripe Portal)",
      obLocationLbl: "欧盟机房位置 (Hetzner)：",
      obUpgradePending: "正在创建 Stripe 支付会话…",
      obUpgradeSandbox: "支付会话已准备（预览模式）：{plan}（{price}/月），收款后自动开通。",
      obDoneDownloadBtn: "下载并安装到我的服务器",
      obRestartBtn: "重新开始",
      obCheckTitle: "前 3 步 (< 5 分钟)",
      obCheck1: "将零知识密钥妥善保存在浏览器之外的安全位置。",
      obCheck2: "上传你的第一份文档或笔记到主权上下文空间。",
      obCheck3: "通过 MCP 连接你的专属智能体，或联邦接入客厅 Bitxu。",
      pricingEyebrow: "透明线性的欧盟定价",
      pricingTitle: "1:1 Hetzner Storage Box 备份定价 — 仅 5 / 10 / 20 TB",
      pricingLead: "免费 2 GB 试用。仅按实际使用的外部 S3 备份存储付费——无捆绑包、无席位费。25 日预扣费 + 5 天宽限零风险自动退订。",
      pricingCta: "选择此方案",
      pricingFreeCta: "免费开始",
      pricingCustomCta: "定制集群方案",
      pricingPerMo: "/月",
      pricingSelfhostNote: "不想付任何月费？下载 Bitxu (ELv2, source-available) 在客厅安装或运行在自有 VPS：€0 许可费，并可与 2 GB 免费层互联。",
      calcTitle: "仅按备份存储付费 — 5 / 10 / 20 TB S3",
      calcSubtitle: "无捆绑包或额外团队节点费。对比科技巨头按人头收费与 Hetzner 5/10/20 TB 独享备份箱。",
      calcLabel: "预计用户数",
      calcGbLabel: "人均预计用量",
      calcBtTitle: "科技巨头云",
      calcBtNote: "固定 €20/人/月（办公、邮箱、网盘与密码；每加一人多交一份钱）。",
      calcBxTitle: "bitXu 备份 S3 (Hetzner Storage Box)",
      calcSaveTitle: "使用 bitXu Cloud 预计节省",
      calcPerUserSuffix: "/人/月（估算）",
      calcBtPerUserSuffix: "/人/月",
      calcTotalPrefix: "总计：",
      calcBtTotalPrefix: "许可总计：",
      calcSavedSuffix: "已省下",
      calcGbNeededLbl: "预计总用量",
      calcGbAvailLbl: "已分配独享存储",
      calcGbFreeLbl: "剩余可用空间",
      calcSharedComputeLbl: "仅限备份 S3（0 € 额外席位/节点费）",
      calcTeamNodeLbl: "仅限备份 S3（0 € 额外席位/节点费）",
      calcUsablePerUserLbl: "人均可用",
      calcUsedLbl: "已用",
      calcBoxSuffix: "个箱",
      calcDisclaimer: "真实口径说明：仅计入外部 S3 备份存储（无捆绑包）。采用 Hetzner BX21 (5 TB €24)、BX31 (10 TB €45)、BX41 (20 TB €89)，超 20 TB 线性叠加。Bitxu 自托管软件免费 (ELv2)。",
      packsTitle: "3 套一键部署的主权套装",
      packsLead: "每个套装在部署前自动校验 CPU、内存、磁盘与部署环境。",
      topoTitle: "统一控制平面，三种独立拓扑。",
      topoHome: "仅客厅/本地 (*.bitxu.home)",
      topoVps: "仅自有 VPS (*.company.cn)",
      topoHybrid: "联邦混合 (家庭 ↔ VPS / Anywhere)",
      replTitle: "关掉巨头服务，开启主权引擎",
      replLead: "真正的开源引擎打包为隔离的 Bitxu 模块，配备统一单点登录。",
      replThArea: "领域",
      replThOss: "开源引擎",
      compTitle: "科技巨头云 vs. bitXu 生态",
      compThDim: "维度",
      compThBt: "传统云（科技巨头）",
      compThBx: "bitXu 主权生态",
      compRows: [
        ["数据所有权", "按月租赁，随时涨价", "100% 归你，运行在本地、VPS 或欧盟加密箱"],
        ["隐私保护", "持续扫描用于画像与广告", "零追踪，内网 DNS + TLS + 零知识加密"],
        ["人工智能", "记忆被锁死，对话训练对方模型", "零留存供应商 + 自有 MCP 记忆中心"],
        ["扩展成本", "按人头收费，规模越大越贵", "免费 2 GB 试用 + 1:1 Hetzner 5/10/20 TB 备份箱 (€4.45–€4.80/TB)"],
        ["断网韧性", "巨头宕机或断网即彻底停摆", "本地优先 Bitxu + 联邦远程访问"]
      ],
      techTitle: "底层架构（透明工程）",
      techH1: "目标无关的控制平面",
      techP1: "Rust 控制平面 (bitxu-ctl)、轻量 K3s 编排、升级前硬件校验、基于 master_instance_id 的单主同步日志、欧盟 Hetzner 存储箱与 SigV4 S3 硬配额，以及 LLDAP+OIDC / Authentik 身份方案。",
      techH2: "1 条命令部署 VPS",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain company.cn --pack pack-pime",
      footer: "bitXu.com — 创建你的上下文。掌控你的数据。拥有你的价值。",
      decimalSep: ".",
      moUnit: "€/月",
      yrUnit: "€/年",
      savedFmt: "€{amount}/月",
      mpEyebrow: "软硬件一体市场 · Coming Soon",
      mpTitle: "即插即用的本地服务器与认证软件卡",
      mpLead: "外部周期性服务（如 5/10/20 TB Hetzner S3 备份）与硬件完全分离。在这里，你可以购买本地基础服务器以及由 bitXu 和第三方软件商预装的硬件卡——插上即用，真正断开大厂依赖。",
      mpLayerServices: "第 1 层 · 订阅服务：5/10/20 TB Hetzner S3 备份",
      mpLayerHardware: "第 2 层 · 软硬件卡片：Coming Soon",
      mpFilterAll: "全部 (8)",
      mpFilterServer: "本地服务器",
      mpFilterStorage: "相册与 S3 存储",
      mpFilterMedia: "影视与音乐",
      mpFilterBusiness: "企业管理",
      mpFilterAi: "本地 AI",
      mpComingSoon: "Coming Soon",
      mpReplacesLbl: "替代：",
      mpHardwareLbl: "硬件规格",
      mpMakerOfficial: "bitXu 官方硬件",
      mpMakerThirdParty: "第三方软件商",
      mpCardBtn: "Coming Soon · 敬请期待",
      mpPartnerBadge: "面向软件制造商 · Coming Soon",
      mpPartnerTitle: "将你的软件预装进本地 Bitxu 服务器一起销售",
      mpPartnerDesc: "无论是财务开票、薪酬人事、影音还是 AI——无需设计 PCB 或囤货。只需基于认证硬件配置打包你的模块，客户即可即插即用。",
      mpStep1: "发布 bitxu-module.json，选择认证硬件规格（存储、企业、影音或 AI/NPU）。",
      mpStep2: "欧盟组装商按单生产与预刷镜像（含 CE 认证与硬件质保）。",
      mpStep3: "通过 Stripe Connect 自动分账：硬件组装商 + 软件制造商 + Bitxu 平台。",
      mpPartnerNote: "零锁定承诺：即使某厂商停运，物理硬件与数据依然归客户所有，继续运行标准 Bitxu OS。"
    },
    hi: {
      docTitle: "bitXu.com — अपना कॉन्टेक्स्ट बनाएं। डेटा और मूल्य के मालिक बनें।",
      langAria: "भाषा",
      navManifesto: "क्यों bitXu",
      navAudiences: "किसके लिए",
      navRoadmap: "रोडमैप",
      navPricing: "कीमतें",
      navMarketplace: "मार्केटप्लेस",
      navOnboarding: "मुफ़्त शुरू करें",
      navOss: "ओपन सोर्स",
      eyebrow: "संप्रभु कॉन्टेक्स्ट इन्फ़्रास्ट्रक्चर · घर, VPS या EU क्लाउड",
      h1: "अपना कॉन्टेक्स्ट बनाएं। अपना डेटा नियंत्रित करें। अपने मूल्य के मालिक बनें।",
      heroSub: "नियंत्रण का शुल्क चुकाए बिना क्लाउड के सभी फ़ायदे पाएं। bitXu बड़ी टेक कंपनियों के AI और क्लाउड टूल को बदलने योग्य साधनों में बदल देता है — जबकि आपके दस्तावेज़, यादें, डेटा मॉडल और AI कॉन्टेक्स्ट 100% आपके रहते हैं।",
      ctaPrimary: "मुफ़्त शुरू करें (2 GB)",
      ctaSecondary: "घोषणापत्र पढ़ें",
      heroPill1: "0 ट्रैकिंग · 0 विज्ञापन प्रोफ़ाइलिंग",
      heroPill2: "2 GB मुफ़्त · कार्ड की ज़रूरत नहीं",
      heroPill3: "EU स्टोरेज · डाउनलोड करने योग्य ELv2",
      fxSovereign: "संप्रभु (bitXu)",
      fxCaptive: "कैद (बड़ी टेक)",
      fxUnplug: "दिग्गजों को हटाएं",
      fxSwap: "AI मॉडल बदलें",
      fxHint: "एक्सेस बदलने के लिए किसी नोड पर क्लिक करें",
      fxCoreTitle: "आपका कॉन्टेक्स्ट",
      fxLivingRoom: "लिविंग रूम",
      fxOrbitTags: ["डॉक", "डेटा", "मेमोरी", "वॉल्ट"],
      fxPersonTitle: "आप",
      fxPersonSubCaptive: "5 अलग कॉन्टेक्स्ट",
      fxSiloPrefix: "कॉन्टेक्स्ट",
      fxStatusSov: "100% आपका · {n} टूल जुड़े",
      fxStatusSovZero: "100% आपका · पूरी तरह अलग",
      fxStatusCap: "आपके बारे में 5 अलग कॉन्टेक्स्ट",
      manEyebrow: "वह प्लेटफ़ॉर्म जिसे वे नहीं चाहते कि आपके पास हो",
      manTitle: "टेक्नो-ओलिगार्क्स से अपना स्वामित्व वापस लें।",
      manLead: "आज ज़करबर्ग (Zuckerberg), पेज (Page), मस्क (Musk), ऑल्टमैन (Altman) और अमोदेई (Amodei) सुविधाजनक टूल देते हैं लेकिन छिपी कीमत वसूलते हैं: वे आपका कॉन्टेक्स्ट कब्ज़ाते हैं, आपका डेटा बेचते हैं और आपके मूल्य को नियंत्रित करते हैं। bitXu इसे उलट देता है। आपका कॉन्टेक्स्ट आपके पास रहता है — उनके प्लेटफ़ॉर्म केवल बदलने योग्य टूल हैं।",
      manPillNote: "→ केवल बदलने योग्य टूल",
      manC1H: "bitXu किस काम आता है",
      manC1P: "एक 24/7 संप्रभु कॉन्टेक्स्ट स्पेस जिसमें आपकी फ़ाइलें, ईमेल, पासवर्ड, कस्टम डेटा मॉडल और AI एजेंट मेमोरी रहती है — कहीं से भी उपलब्ध, बिना स्वामित्व खोए।",
      manC2H: "क्लाउड के लाभ, नियंत्रण का टोल शून्य",
      manC2P: "24/7 उपलब्धता, मोबाइल सिंक, एन्क्रिप्टेड EU स्टोरेज और वन-क्लिक ऐप्स पाएं — बिना प्रति-यूज़र लॉक-इन या गुप्त मूल्य वृद्धि के।",
      manC3H: "कमान आपके हाथ में",
      manC3P: "2 GB मुफ़्त स्तर से शुरू करें, समर्पित Hetzner EU बॉक्स से बढ़ाएं, या ELv2 कोड डाउनलोड कर अपने लिविंग रूम में Bitxu या अपने VPS पर चलाएं।",
      whyEyebrow: "मुफ़्त क्यों · अलग क्यों",
      whyTitle: "आज़माने के लिए मुफ़्त — क्लाउड को द्वितीयक बनाने के लिए निर्मित",
      whyLead: "फ़ाइलों को कैद करने वाले दूसरे क्लाउड के उलट, bitXu आसान S3 बैकअप देता है और तकनीकी उपयोगकर्ताओं को अपने सर्वर पर इंस्टॉल करने की आज़ादी देता है। LLM और एजेंट हार्नेस दोनों बदलें, आपका कॉन्टेक्स्ट सुरक्षित रहता है — और प्लग एंड प्ले लोकल सर्वर किसी भी डिस्कनेक्शन को झेल लेता है।",
      audEyebrow: "हर ज़रूरत के लिए",
      audTitle: "घर, पेशेवरों और व्यवसायों के लिए एक ही संप्रभु आधार",
      audLead: "चाहे आप पारिवारिक फ़ोटो बचा रहे हों, स्वतंत्र शोध या पूरी कंपनी का संचालन — इन्फ़्रास्ट्रक्चर आपका है, अब अपनी ही बुद्धि का किराया देना बंद करें।",
      roadEyebrow: "आगे क्या तैयार हो रहा है",
      roadTitle: "कम लागत वाले बिज़नेस सर्वर और नेटवर्क आउटेज सुरक्षा",
      roadLead: "संप्रभुता केवल गोपनीयता नहीं है — इसका मतलब है कि कीमतें बढ़ें, खाते बंद हों या इंटरनेट चला जाए, तब भी आपका काम चलता रहे।",
      obEyebrow: "साइन-अप और ऑनबोर्डिंग · 4 स्पष्ट चरण",
      obTitle: "bitXu.com से जुड़कर आप किस दुनिया में आते हैं",
      obLead: "संप्रभुता कानूनी फ़ुटनोट में नहीं छिपनी चाहिए: स्पेस बनाने से पहले जानें कि क्या आपका है, क्या मुफ़्त है और इसे घर कैसे ले जाएं।",
      obSteps: ["संकल्प", "स्पेस व रास्ता", "क्या चालू करें", "स्पेस तैयार"],
      obS1Title: "1. Bitxu के 3 नियम: कॉन्टेक्स्ट संप्रभुता",
      obS1Sub: "AI मॉडल हर कुछ महीनों में बदलेंगे, पर आपका कॉन्टेक्स्ट — दस्तावेज़, डेटा मॉडल और एजेंट मेमोरी — हमेशा आपका रहेगा।",
      obP1Tag: "सच्चा स्वामित्व",
      obP1H: "कॉन्टेक्स्ट संप्रभुता",
      obP1P: "एक हमेशा-ऑन स्पेस जहाँ आपके दस्तावेज़, डेटा मॉडल और AI मेमोरी सुरक्षित रहते हैं। शून्य ट्रैकिंग, शून्य बाहरी ट्रेनिंग।",
      obP2Tag: "स्व-होस्ट करने योग्य",
      obP2H: "डाउनलोड करने योग्य कोड (ELv2)",
      obP2P: "जब चाहें लिविंग रूम में Bitxu लगाएं या अपने VPS पर चलाएं — मुफ़्त डाउनलोड करें, हम पर निर्भर नहीं।",
      obP3Tag: "पहले दिन से ईमानदार",
      obP3H: "2 GB मुफ़्त, कार्ड की ज़रूरत नहीं",
      obP3P: "आज हमारे EU सर्वर पर 2 GB मुफ़्त से शुरू करें। ज़्यादा स्थान चाहिए तो Hetzner बॉक्स (1, 5, 10 या 20 TB) लें, भुगतान के बाद स्वतः सक्रिय — या लिविंग रूम में Bitxu जोड़कर मुफ़्त रहें।",
      obEmailLbl: "आपका ईमेल",
      obEmailPlaceholder: "you@domain.com",
      obSlugLbl: "आपके कॉन्टेक्स्ट स्पेस का नाम",
      obSlugPlaceholder: "my-home",
      obSlugPreviewPrefix: "आपका स्पेस यहाँ होगा:",
      obLicenseNote: "लाइसेंस पारदर्शिता: Bitxu कोर Elastic License 2.0 (ELv2, source-available) के तहत जारी है। व्यक्तिगत या आंतरिक व्यावसायिक उपयोग के लिए मुफ़्त डाउनलोड व स्व-होस्ट करें; केवल इसे तीसरे पक्ष को मैनेज्ड SaaS की तरह बेचना प्रतिबंधित है।",
      obErrEmail: "जारी रखने के लिए मान्य ईमेल दर्ज करें।",
      obErrSlug: "3 से 32 अक्षरों का नाम चुनें (अक्षर, अंक या हाइफ़न)।",
      obNext: "अगला चरण →",
      obBack: "← वापस",
      obFinish: "मेरा संप्रभु स्पेस बनाएं →",
      obCreating: "स्पेस तैयार हो रहा है…",
      obS2Title: "2. आपका स्पेस और विस्तार के रास्ते",
      obS2Sub: "2 GB मुफ़्त शुरू करें, असीमित ट्रैफ़िक वाला Hetzner EU बॉक्स चुनें (1, 5, 10 या 20 TB), या लिविंग रूम में Bitxu / VPS पर स्व-होस्ट करें।",
      obQuotaHead: "मुफ़्त स्तर शामिल: 2 GB हमेशा-ऑन कॉन्टेक्स्ट स्पेस",
      obQuotaBadge: "€0/माह · कार्ड नहीं",
      obQuotaMeta: "हमारा सर्वर कंप्यूट, डेटाबेस और MCP मेमोरी चलाता है। भुगतान प्लान केवल Stripe से पुष्टि के बाद Hetzner (जर्मनी/फ़िनलैंड) बॉक्स स्वतः सक्रिय करते हैं।",
      obPathFreeChip: "शुरुआत के लिए श्रेष्ठ",
      obPathFreeH: "मुफ़्त स्तर · कॉन्टेक्स्ट",
      obPathFreePrice: "€0/माह",
      obPathFreeP: "2 GB हमेशा-ऑन और 10 GB/माह ट्रैफ़िक शामिल। आज़माने या लिविंग रूम Bitxu के ब्रिज के लिए आदर्श।",
      obPathCloudChip: "Hetzner Storage Box · केवल बैकअप",
      obPathCloudH: "बाहरी बैकअप S3 (5 / 10 / 20 TB)",
      obPathCloudPrice: "€24/माह से (5 TB)",
      obPathCloudP: "S3 लेयर के साथ 1:1 Hetzner BX21/BX31/BX41। केवल बाहरी बैकअप: रद्द होने पर भी लाइव ऐप्स चालू। 25 तारीख को प्री-बिलिंग (5-दिन ग्रेस)।",
      obPathSelfChip: "€0 लाइसेंस",
      obPathSelfH: "स्व-होस्टेड (घर / VPS)",
      obPathSelfPrice: "€0 / आपकी डिस्क",
      obPathSelfP: "लिविंग रूम में Bitxu लगाने या अपने VPS पर चलाने के लिए डाउनलोड करें। मुफ़्त स्तर से सिंक करने योग्य।",
      obPlanSelectLbl: "Hetzner Storage Box बैकअप क्षमता चुनें (5 / 10 / 20 TB, Stripe भुगतान के बाद स्वतः सक्रिय):",
      obS3EuNote: "केवल बैकअप S3 · fsn1 (DE) या hel1 (FI) · असीमित ट्रैफ़िक · 100 सब-अकाउंट · RAID + चेकसम (सिंगल EU होस्ट) · 25 तारीख प्री-बिलिंग + 5 दिन ग्रेस।",
      obSelfhostH: "1 कमांड में संप्रभु डिप्लॉय",
      obSelfhostP: "लिविंग रूम में Bitxu लगाने या कस्टम VPS पर वही कंट्रोल प्लेन चलाएं और अपने 2 GB मुफ़्त ब्रिज से जोड़ें।",
      obGithubBtn: "GitHub से कोड डाउनलोड करें (bitxu-com)",
      obS3Title: "3. आज आप क्या बंद और क्या चालू करते हैं?",
      obS3Sub: "जिन बड़ी टेक सेवाओं को बदलना चाहते हैं उन्हें चुनें। हम सही पैक सुझाएंगे और 4 रेजिडेंसी मोड दिखाएंगे।",
      obRecPackLbl: "सुझाया गया Bitxu पैक",
      obRecSpaceLbl: "अनुमानित स्थान",
      obRecSaveLbl: "अनुमानित मासिक बचत",
      obResTitle: "हर डेटा कहाँ रहेगा, आप तय करें (रेजिडेंसी मोड)",
      obResSub: "बिना डेटा खोए कभी भी किसी ऐप का रेजिडेंसी मोड बदलें।",
      obS4Badge: "स्पेस तैयार",
      obModeLive: "API द्वारा सक्रिय (पे-फ़र्स्ट · Hetzner EU)",
      obModePreview: "लोकल पूर्वावलोकन (इस ब्राउज़र से API अनुपलब्ध)",
      obS4Title: "4. आपका संप्रभु कॉन्टेक्स्ट स्पेस तैयार है",
      obS4Sub: "आगे बढ़ने से पहले अपनी ज़ीरो-नॉलेज रिकवरी कुंजी सेव करें: यह केवल आपके ब्राउज़र में बनती है और कभी बाहर नहीं भेजी जाती।",
      obSumSpaceLbl: "आपका स्पेस और कोटा",
      obSumQuotaFmt: "{used} / {total} GB · शामिल ट्रैफ़िक: {egress} GB/माह",
      obSumQuotaUnlimitedFmt: "{used} / {total} · असीमित ट्रैफ़िक (Hetzner EU)",
      obZkLbl: "ज़ीरो-नॉलेज कुंजी (लोकल)",
      obZkChip: "ब्राउज़र से बाहर नहीं जाती",
      obZkWarn: "आपके डिवाइस पर CSPRNG से जनरेट। खोने पर Bitxu इसे पुनर्प्राप्त नहीं कर सकता।",
      obZkCopy: "कुंजी कॉपी करें",
      obZkCopied: "कॉपी हो गई ✓",
      obZkDownload: ".txt डाउनलोड करें",
      obUpgradeBtn: "बैकअप सब्सक्राइब / अपग्रेड करें (Stripe)",
      obUpgradeFreeNote: "आप मुफ़्त ट्रायल (2 GB लोकल) पर हैं। कभी भी Hetzner बैकअप बॉक्स लें: 5 TB (€24), 10 TB (€45), या 20 TB (€89)।",
      obCheckoutCanceled: "Stripe चेकआउट रद्द। कोई Hetzner बॉक्स ऑर्डर नहीं हुआ (ज़ीरो रिस्क)।",
      obCheckoutSuccess: "Stripe भुगतान पुष्टि हो गई! आपका Hetzner Storage Box सक्रिय हो रहा है…",
      obPortalReturned: "Stripe Portal से वापस लौट आए। स्थिति अपडेट की गई।",
      obPortalSandbox: "Stripe Portal तैयार (पूर्वावलोकन): लाइव Stripe जुड़ने पर कार्ड, टैक्स ID और रद्दीकरण यहाँ से प्रबंधित करें।",
      obGraceAlertFmt: "भुगतान लंबित — {deadline} तक 5-दिन की ग्रेस अवधि। Stripe Portal में कार्ड अपडेट करें। आपके लोकल Bitxu ऐप्स 100% चालू हैं।",
      obNextChargeLbl: "अगला शुल्क (25 तारीख):",
      obNoInvoices: "अभी कोई इनवॉइस नहीं है। Stripe भुगतान के बाद दिखेंगे।",
      obViewStripeBtn: "Stripe पर देखें / भुगतान करें",
      obDownloadPdfBtn: "PDF डाउनलोड करें",
      obInvoicesTitle: "इनवॉइस (PDF डाउनलोड)",
      obRefreshBillingBtn: "स्थिति और इनवॉइस रिफ़्रेश करें",
      obBillingRoleNote: "केवल बाहरी बैकअप S3 (भुगतान न होने पर भी लाइव ऐप्स 100% चालू)। 25 तारीख को प्री-बिलिंग; 5 दिन के ग्रेस के बाद ऑटो-डिलीट।",
      obBillingTitle: "सदस्यता, 25 तारीख प्री-बिलिंग और इनवॉइस",
      obPortalBtn: "कार्ड और प्लान प्रबंधित करें (Stripe Portal)",
      obLocationLbl: "EU डेटासेंटर स्थान (Hetzner):",
      obUpgradePending: "Stripe चेकआउट सत्र बनाया जा रहा है…",
      obUpgradeSandbox: "चेकआउट सत्र तैयार (पूर्वावलोकन): {plan} ({price}/माह)। भुगतान के बाद बॉक्स स्वतः सक्रिय होगा।",
      obDoneDownloadBtn: "डाउनलोड करें और अपने सर्वर पर इंस्टॉल करें",
      obRestartBtn: "फिर से शुरू करें",
      obCheckTitle: "पहले 3 कदम (< 5 मिनट)",
      obCheck1: "ज़ीरो-नॉलेज कुंजी को ब्राउज़र के बाहर सुरक्षित रखें।",
      obCheck2: "अपना पहला दस्तावेज़ या नोट संप्रभु स्पेस में अपलोड करें।",
      obCheck3: "MCP से अपना एजेंट जोड़ें या लिविंग रूम में Bitxu कनेक्ट करें।",
      pricingEyebrow: "पारदर्शी और लीनियर EU मूल्य",
      pricingTitle: "1:1 Hetzner Storage Box बैकअप मूल्य — केवल 5 / 10 / 20 TB",
      pricingLead: "2 GB मुफ़्त ट्रायल। केवल बाहरी S3 बैकअप स्टोरेज का भुगतान करें — कोई बंडल या सीट शुल्क नहीं। 25 तारीख प्री-बिलिंग + 5 दिन ग्रेस।",
      pricingCta: "प्लान चुनें",
      pricingFreeCta: "मुफ़्त शुरू करें",
      pricingCustomCta: "कस्टम क्लस्टर बनाएं",
      pricingPerMo: "/माह",
      pricingSelfhostNote: "शून्य मासिक शुल्क पसंद है? Bitxu (ELv2, source-available) डाउनलोड करें और लिविंग रूम में Bitxu या अपने VPS पर चलाएं: €0 लाइसेंस।",
      calcTitle: "केवल बैकअप स्टोरेज का भुगतान — 5 / 10 / 20 TB S3",
      calcSubtitle: "कोई बंडल या अतिरिक्त नोड शुल्क नहीं। प्रति-यूज़र बिग टेक शुल्क की तुलना Hetzner 5/10/20 TB बैकअप बॉक्स से करें।",
      calcLabel: "अनुमानित उपयोगकर्ता",
      calcGbLabel: "प्रति उपयोगकर्ता अनुमानित खपत",
      calcBtTitle: "बड़ी टेक क्लाउड",
      calcBtNote: "निश्चित €20/यूज़र/माह (ऑफिस, ईमेल, ड्राइव और पासवर्ड; प्रति व्यक्ति शुल्क)।",
      calcBxTitle: "bitXu बैकअप S3 (Hetzner Storage Box)",
      calcSaveTitle: "bitXu Cloud से अनुमानित बचत",
      calcPerUserSuffix: "/यूज़र/माह (अनुमानित)",
      calcBtPerUserSuffix: "/यूज़र/माह",
      calcTotalPrefix: "कुल:",
      calcBtTotalPrefix: "कुल सीटें:",
      calcSavedSuffix: "बचत",
      calcGbNeededLbl: "कुल अनुमानित खपत",
      calcGbAvailLbl: "कुल डेडिकेटेड स्टोरेज",
      calcGbFreeLbl: "शेष खाली स्थान",
      calcSharedComputeLbl: "केवल बैकअप S3 (0 € अतिरिक्त सीट शुल्क)",
      calcTeamNodeLbl: "केवल बैकअप S3 (0 € अतिरिक्त सीट शुल्क)",
      calcUsablePerUserLbl: "प्रति यूज़र उपलब्ध",
      calcUsedLbl: "उपयोग",
      calcBoxSuffix: "बॉक्स",
      calcDisclaimer: "ईमानदार तुलना: केवल बाहरी S3 बैकअप क्षमता (कोई बंडल नहीं)। Hetzner BX21 (5 TB €24), BX31 (10 TB €45), BX41 (20 TB €89)। Bitxu स्व-होस्ट सॉफ़्टवेयर मुफ़्त (ELv2)।",
      packsTitle: "एक क्लिक में 3 संप्रभुता पैक",
      packsLead: "हर पैक इंस्टॉलेशन से पहले CPU, RAM, डिस्क और प्रोफ़ाइल जांचता है।",
      topoTitle: "एक कंट्रोल प्लेन। तीन स्वतंत्र टोपोलॉजी।",
      topoHome: "केवल घर (*.bitxu.home)",
      topoVps: "केवल अपना VPS (*.company.in)",
      topoHybrid: "फ़ेडरेटेड हाइब्रिड (घर ↔ VPS / Anywhere)",
      replTitle: "क्या बंद करें और क्या चालू करें",
      replLead: "असली ओपन सोर्स इंजन, यूनिफ़ाइड SSO के साथ अलग-थलग Bitxu मॉड्यूल के रूप में।",
      replThArea: "क्षेत्र",
      replThOss: "ओपन सोर्स इंजन",
      compTitle: "बड़ी टेक क्लाउड बनाम bitXu इकोसिस्टम",
      compThDim: "आयाम",
      compThBt: "पारंपरिक क्लाउड (बड़ी टेक)",
      compThBx: "bitXu इकोसिस्टम",
      compRows: [
        ["डेटा स्वामित्व", "किराए पर और कीमत बढ़ने के जोखिम में", "100% आपका — घर, VPS या एन्क्रिप्टेड EU बॉक्स में"],
        ["गोपनीयता", "विज्ञापन व प्रोफ़ाइलिंग के लिए स्कैनिंग", "शून्य ट्रैकर। आंतरिक DNS + TLS + ज़ीरो-नॉलेज एन्क्रिप्शन"],
        ["आर्टिफ़िशियल इंटेलिजेंस", "कैद मेमोरी; चैट से उनके मॉडल ट्रेन होते हैं", "0-रिटेंशन प्रदाता + आपकी अपनी MCP मेमोरी"],
        ["स्केलेबिलिटी", "हर महीने प्रति यूज़र बढ़ते शुल्क", "2 GB मुफ़्त ट्रायल + 1:1 Hetzner 5/10/20 TB बैकअप बॉक्स (€4.45–€4.80/TB)"],
        ["आउटेज सुरक्षा", "क्लाउड या इंटरनेट बंद होते ही सब ठप", "लोकल-फ़र्स्ट Bitxu + फ़ेडरेटेड रिमोट एक्सेस"]
      ],
      techTitle: "अंदर की तकनीक (पारदर्शी इंजीनियरिंग)",
      techH1: "टारगेट-अज्ञेय आर्किटेक्चर",
      techP1: "Rust कंट्रोल प्लेन (bitxu-ctl), हल्का K3s ऑर्केस्ट्रेशन, अपग्रेड-पूर्व हार्डवेयर गेट, सिंगल-राइटर सिंक लॉग, EU Hetzner स्टोरेज बॉक्स व SigV4 S3 हार्ड कोटा और LLDAP+OIDC / Authentik प्रोफ़ाइल।",
      techH2: "1-कमांड VPS बूटस्ट्रैप",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain company.in --pack pack-pime",
      footer: "bitXu.com — अपना कॉन्टेक्स्ट बनाएं। डेटा नियंत्रित करें। अपने मूल्य के मालिक बनें।",
      decimalSep: ".",
      moUnit: "€/माह",
      yrUnit: "€/वर्ष",
      savedFmt: "€{amount}/माह",
      mpEyebrow: "हार्डवेयर व सॉफ़्टवेयर मार्केटप्लेस · Coming Soon",
      mpTitle: "प्लग-इन लोकल सर्वर और प्रमाणित सॉफ़्टवेयर कार्ड",
      mpLead: "आवर्ती बाहरी सेवाएं (जैसे 5/10/20 TB Hetzner S3 बैकअप) हार्डवेयर से अलग हैं। यहां आप बेस लोकल सर्वर और bitXu व थर्ड-पार्टी निर्माताओं के प्री-कॉन्फ़िगर्ड कार्ड खरीद सकेंगे।",
      mpLayerServices: "लेयर 1 · आवर्ती सेवाएं: 5/10/20 TB Hetzner S3 बैकअप",
      mpLayerHardware: "लेयर 2 · हार्डवेयर + सॉफ़्टवेयर कार्ड: Coming Soon",
      mpFilterAll: "सभी (8)",
      mpFilterServer: "लोकल सर्वर",
      mpFilterStorage: "फ़ोटो व S3 स्टोरेज",
      mpFilterMedia: "फ़िल्में व संगीत",
      mpFilterBusiness: "बिज़नेस व SMB",
      mpFilterAi: "लोकल AI",
      mpComingSoon: "Coming Soon",
      mpReplacesLbl: "बदलता है:",
      mpHardwareLbl: "हार्डवेयर प्रोफ़ाइल",
      mpMakerOfficial: "bitXu हार्डवेयर",
      mpMakerThirdParty: "थर्ड-पार्टी निर्माता",
      mpCardBtn: "Coming Soon · प्रीव्यू",
      mpPartnerBadge: "सॉफ़्टवेयर निर्माताओं के लिए · Coming Soon",
      mpPartnerTitle: "अपने सॉफ़्टवेयर को Bitxu सर्वर के अंदर हार्डवेयर सहित बेचें",
      mpPartnerDesc: "इनवॉइसिंग, पेरोल, मीडिया या AI—बिना PCB डिज़ाइन या इन्वेंट्री जोखिम के। प्रमाणित प्रोफ़ाइल पर अपना मॉड्यूल पैक करें।",
      mpStep1: "प्रमाणित हार्डवेयर प्रोफ़ाइल के लिए bitxu-module.json प्रकाशित करें।",
      mpStep2: "EU असेंबलर ऑर्डर पर तैयार और फ्लैश करते हैं (CE और वारंटी सहित)।",
      mpStep3: "Stripe Connect से ऑटो स्प्लिट: हार्डवेयर + सॉफ़्टवेयर निर्माता + Bitxu शुल्क।",
      mpPartnerNote: "शून्य लॉक-इन: विक्रेता बंद होने पर भी हार्डवेयर आपका रहता है और मानक Bitxu OS चलाता है।"
    },
    es: {
      docTitle: "bitXu.com — Crea tu contexto. Controla tus datos. Posee tu valor.",
      langAria: "Idioma",
      navManifesto: "Por qué bitXu",
      navAudiences: "Para quién",
      navRoadmap: "Hoja de ruta",
      navPricing: "Precios",
      navMarketplace: "Marketplace",
      navOnboarding: "Empezar gratis",
      navOss: "Open Source",
      eyebrow: "Infraestructura de Contexto Soberano · Casa, VPS o Nube UE",
      h1: "Crea tu contexto. Controla tus datos. Sé dueño de tu valor.",
      heroSub: "Aprovecha todas las ventajas de la nube sin pagar el peaje del control. bitXu convierte las suites de IA y nube de las Big Tech en simples herramientas intercambiables: tus documentos, recuerdos, modelos de datos y contexto de IA siguen siendo 100% tuyos.",
      ctaPrimary: "Empezar gratis (2 GB)",
      ctaSecondary: "Leer el manifiesto",
      heroPill1: "0% rastreo · 0% perfilado",
      heroPill2: "2 GB gratis · Sin tarjeta",
      heroPill3: "Almacenamiento UE · ELv2 descargable",
      fxSovereign: "Soberano (bitXu)",
      fxCaptive: "Cautivo (Big Tech)",
      fxUnplug: "Desconectar oligarcas",
      fxSwap: "Cambiar modelo IA",
      fxHint: "Haz clic en un nodo para alternar acceso",
      fxCoreTitle: "TU CONTEXTO",
      fxLivingRoom: "Salón",
      fxOrbitTags: ["Docs", "Datos", "Memoria", "Vault"],
      fxPersonTitle: "TÚ",
      fxPersonSubCaptive: "5 contextos separados",
      fxSiloPrefix: "Contexto",
      fxStatusSov: "100% Tuyo · {n} herramienta(s) conectadas",
      fxStatusSovZero: "100% Tuyo · Aislado",
      fxStatusCap: "5 contextos separados sobre ti",
      manEyebrow: "La plataforma que no quieren que tengas",
      manTitle: "Recupera la propiedad frente a los tecnoligarcas.",
      manLead: "Hoy, Zuckerberg, Page, Musk, Altman y Amodei te dan comodidad con un precio oculto: capturan tu contexto, venden tus datos, entrenan sus modelos con tu vida y controlan tu valor. bitXu invierte la regla. Tu contexto vive en tu Núcleo Soberano: sus plataformas pasan a ser herramientas intercambiables.",
      manPillNote: "→ Solo herramientas intercambiables",
      manC1H: "Para qué sirve bitXu",
      manC1P: "Un Espacio de Contexto Soberano siempre disponible donde viven tus archivos, correo, contraseñas, modelos de datos y memoria de agentes de IA, sin renunciar nunca a la propiedad.",
      manC2H: "Ventajas del cloud, cero peaje",
      manC2P: "Disponibilidad 24/7, sincronización móvil, almacenamiento cifrado en la UE y apps en un clic, sin impuestos por usuario ni subidas silenciosas de precio.",
      manC3H: "Mandas tú sobre tus datos",
      manC3P: "Empieza con 2 GB gratis, amplía con cajas dedicadas Hetzner UE o descarga el código ELv2 para instalarte un Bitxu en el salón o en tu propio VPS.",
      whyEyebrow: "Por qué es gratis · Por qué es diferente",
      whyTitle: "Gratis para que lo pruebes — hecho para que la nube sea secundaria",
      whyLead: "A diferencia de otras nubes que te regalan espacio para atraparte, bitXu te da un backup S3 sencillo si buscas comodidad, te deja instalarlo en tu servidor si sabes hacerlo, conserva tu contexto al cambiar de LLM o de harness, y con un servidor local Plug & Play sobrevives a cualquier desconexión.",
      audEyebrow: "Pensado para cada escala",
      audTitle: "Una base soberana para particulares, profesionales y negocios",
      audLead: "Ya protejas recuerdos familiares, tu conocimiento profesional o toda una empresa, la infraestructura es tuya y dejas de pagar alquiler por tu propio valor.",
      roadEyebrow: "Lo que estamos preparando",
      roadTitle: "Tu negocio en un servidor low-cost y protección ante apagadas",
      roadLead: "La soberanía va más allá de la privacidad: significa seguir operando aunque suban las tarifas, cierren cuentas o se caiga la red.",
      obEyebrow: "Registro y Onboarding · 4 pasos claros",
      obTitle: "En qué mundo entras al registrarte en bitXu.com",
      obLead: "La soberanía no es letra pequeña al pie de página: antes de crear tu espacio queda claro qué es tuyo, qué es gratuito y cómo llevártelo cuando quieras.",
      obSteps: ["El Pacto", "Espacio y Camino", "Qué activas", "Espacio listo"],
      obS1Title: "1. Las 3 reglas de Bitxu: Soberanía del Contexto",
      obS1Sub: "Los modelos de IA cambiarán cada pocos meses, pero tu contexto —documentos, modelos de datos y memoria de agentes— sigue siendo tuyo para siempre.",
      obP1Tag: "Propiedad real",
      obP1H: "Soberanía del Contexto",
      obP1P: "Un espacio siempre disponible en red donde viven tus documentos, tus modelos de datos y la memoria de tus agentes. Cero rastreo y cero entrenamiento de modelos ajenos.",
      obP2Tag: "Autoalojable",
      obP2H: "Código descargable (ELv2)",
      obP2P: "Si mañana quieres instalar un Bitxu en el salón o en un VPS propio, lo descargas y lo ejecutas gratis sin depender de nosotros.",
      obP3Tag: "Honesto desde el día 1",
      obP3H: "Capa gratuita de 2 GB sin tarjeta",
      obP3P: "Empiezas hoy en nuestro servidor europeo con 2 GB gratuitos. Cuando necesites más espacio, eliges una caja dedicada Hetzner (1, 5, 10 o 20 TB) activada tras el pago — o conectas un Bitxu en el salón y sigues gratis.",
      obEmailLbl: "Tu correo",
      obEmailPlaceholder: "tu@dominio.es",
      obSlugLbl: "Nombre de tu espacio de contexto",
      obSlugPlaceholder: "mi-hogar",
      obSlugPreviewPrefix: "Tu espacio vivirá en:",
      obLicenseNote: "Transparencia de licencia: el núcleo de Bitxu se publica bajo Elastic License 2.0 (ELv2, source-available). Puedes descargarlo, modificarlo y autoalojarlo gratis para uso personal o interno de empresa; solo se restringe revenderlo como SaaS gestionado a terceros.",
      obErrEmail: "Introduce un correo electrónico válido para continuar.",
      obErrSlug: "Elige un nombre de espacio de 3 a 32 caracteres (letras, números o guiones).",
      obNext: "Siguiente paso →",
      obBack: "← Atrás",
      obFinish: "Crear mi Espacio Soberano →",
      obCreating: "Aprovisionando espacio…",
      obS2Title: "2. Tu espacio y los caminos de crecimiento",
      obS2Sub: "Elige empezar gratis con 2 GB, contratar una caja dedicada Hetzner UE (1, 5, 10 o 20 TB con tráfico ilimitado) o autoalojar cuando te instales un Bitxu en el salón / VPS.",
      obQuotaHead: "Capa gratuita incluida: 2 GB de contexto siempre conectado",
      obQuotaBadge: "0 €/mes · Sin tarjeta",
      obQuotaMeta: "Nuestro servidor gestiona el cómputo, la BD y la memoria MCP. Los planes de pago crean automáticamente tu propia caja dedicada en Hetzner (Alemania/Finlandia, 100% UE) solo tras confirmar el pago.",
      obPathFreeChip: "Recomendado para empezar",
      obPathFreeH: "Capa Gratuita · Contexto",
      obPathFreePrice: "0 €/mes",
      obPathFreeP: "2 GB siempre conectados y 10 GB/mes de tráfico. Ideal para probar Bitxu o usarlo como puente gratuito cuando te instales un Bitxu en el salón.",
      obPathCloudChip: "Hetzner Storage Box · Solo backup",
      obPathCloudH: "Backup S3 externo (5 / 10 / 20 TB)",
      obPathCloudPrice: "Desde 24 €/mes (5 TB)",
      obPathCloudP: "Reventa 1:1 Hetzner BX21/BX31/BX41 con capa S3. Solo backups externos: tus apps siguen activas si cancelas. Cobro día 25 (5 días de gracia).",
      obPathSelfChip: "0 € licencia",
      obPathSelfH: "Autoalojamiento (Casa / VPS)",
      obPathSelfPrice: "0 € / tu disco",
      obPathSelfP: "Descarga Bitxu para instalarte un Bitxu en el salón o en un VPS propio. Capacidad ilimitada en tu disco y federable con la capa gratuita.",
      obPlanSelectLbl: "Elige capacidad de backup Hetzner Storage Box (5 / 10 / 20 TB, alta auto tras pago Stripe):",
      obS3EuNote: "Solo backup S3 · fsn1 (DE) o hel1 (FI) · Tráfico ilimitado · 100 subcuentas · RAID + checksums (host único UE) · Cobro día 25 con 5 días de gracia.",
      obSelfhostH: "Despliegue soberano en 1 comando",
      obSelfhostP: "Corre el mismo plano de control cuando te instales un Bitxu en el salón o en un VPS propio. Después puedes federarlo con tu espacio gratuito de 2 GB.",
      obGithubBtn: "Descargar código en GitHub (bitxu-com)",
      obS3Title: "3. ¿Qué apagas y qué activas hoy?",
      obS3Sub: "Marca los servicios Big Tech que quieres sustituir. Te recomendamos el Pack Bitxu adecuado y te mostramos los 4 Modos de Residencia.",
      obRecPackLbl: "Pack Bitxu recomendado",
      obRecSpaceLbl: "Espacio orientativo",
      obRecSaveLbl: "Ahorro estimado vs Big Tech",
      obResTitle: "Tú decides dónde vive cada dato (Modos de Residencia)",
      obResSub: "Puedes cambiar el modo de residencia de cada aplicación en cualquier momento sin perder tus datos.",
      obS4Badge: "Espacio preparado",
      obModeLive: "Aprovisionado vía API (Pay-First · Hetzner UE)",
      obModePreview: "Vista previa local (API no accesible desde este navegador)",
      obS4Title: "4. Tu Espacio de Contexto Soberano está listo",
      obS4Sub: "Guarda tu clave de recuperación Zero-Knowledge antes de continuar: se genera solo en tu navegador y nunca sale de tu dispositivo.",
      obSumSpaceLbl: "Tu espacio y cuota",
      obSumQuotaFmt: "{used} / {total} GB · Egress incluido: {egress} GB/mes",
      obSumQuotaUnlimitedFmt: "{used} / {total} · Tráfico ilimitado (Hetzner UE)",
      obZkLbl: "Clave Zero-Knowledge (local)",
      obZkChip: "Nunca sale del navegador",
      obZkWarn: "Generada con CSPRNG en tu dispositivo. Bitxu no puede leer tus backups ni recuperar esta clave si la pierdes.",
      obZkCopy: "Copiar clave",
      obZkCopied: "Clave copiada ✓",
      obZkDownload: "Descargar .txt",
      obUpgradeBtn: "Suscribir / Ampliar backup (Stripe)",
      obUpgradeFreeNote: "Estás en la prueba gratuita (2 GB local). Añade backup S3 Hetzner cuando quieras: 5 TB (24 €), 10 TB (45 €) o 20 TB (89 €).",
      obCheckoutCanceled: "Checkout cancelado. No se ha contratado ninguna caja Hetzner (riesgo cero).",
      obCheckoutSuccess: "¡Pago Stripe confirmado! Aprovisionando tu Hetzner Storage Box de backup…",
      obPortalReturned: "Has vuelto del Portal Stripe. Estado actualizado.",
      obPortalSandbox: "Portal Stripe listo (vista previa): gestiona tarjeta, NIF y cancelación al conectar Stripe real.",
      obGraceAlertFmt: "Pago pendiente — 5 días de gracia hasta {deadline}. Actualiza tu tarjeta en el Portal Stripe. Tus apps locales siguen 100% activas.",
      obNextChargeLbl: "Próximo cobro (día 25):",
      obNoInvoices: "Sin facturas todavía. Aparecen tras el pago en Stripe.",
      obViewStripeBtn: "Ver / Pagar en Stripe",
      obDownloadPdfBtn: "Descargar PDF",
      obInvoicesTitle: "Facturas (descarga PDF)",
      obRefreshBillingBtn: "Actualizar estado y facturas",
      obBillingRoleNote: "Solo backup S3 externo (cero caída en tus apps locales si impagas o cancelas). Cobro el día 25; 5 días de gracia antes de baja auto en Hetzner.",
      obBillingTitle: "Suscripción, cobro día 25 y facturas",
      obPortalBtn: "Gestionar tarjeta y plan (Stripe Portal)",
      obLocationLbl: "Ubicación UE (Hetzner):",
      obUpgradePending: "Creando sesión de Stripe Checkout…",
      obUpgradeSandbox: "Sesión de pago preparada (modo vista previa): plan {plan} ({price}/mes). La caja se activa automáticamente tras cobrar.",
      obDoneDownloadBtn: "Descargar e instalar en mi servidor",
      obRestartBtn: "Volver a empezar",
      obCheckTitle: "Primeros 3 pasos (< 5 min)",
      obCheck1: "Guarda la clave Zero-Knowledge en un lugar seguro fuera del navegador.",
      obCheck2: "Sube tu primer documento o nota al Espacio de Contexto Soberano.",
      obCheck3: "Conecta tu Agente Soberano vía MCP o federa un Bitxu en el salón.",
      pricingEyebrow: "Precios transparentes y lineales UE",
      pricingTitle: "Precio 1:1 Hetzner Storage Box backup — solo 5 / 10 / 20 TB",
      pricingLead: "Prueba Bitxu gratis (2 GB). Paga solo por el almacenamiento S3 de backup que uses — sin paquetes ni licencias por persona. Cobro día 25 con 5 días de gracia.",
      pricingCta: "Elegir este plan",
      pricingFreeCta: "Empezar gratis",
      pricingCustomCta: "Planificar clúster",
      pricingPerMo: "/mes",
      pricingSelfhostNote: "¿Prefieres cero cuotas mensuales? Descarga Bitxu (ELv2, source-available) e instálate un Bitxu en el salón o en un VPS propio: 0 € de licencia y federable con tu capa gratuita de 2 GB.",
      calcTitle: "Paga solo por backup — 5 / 10 / 20 TB S3",
      calcSubtitle: "Sin paquetes ni nodos extra. Compara licencias por usuario frente a cajas Hetzner Storage Box (5, 10, 20 TB o cajas de 20 TB apiladas).",
      calcLabel: "Usuarios estimados",
      calcGbLabel: "Consumo estimado por usuario",
      calcBtTitle: "Nube Big Tech",
      calcBtNote: "20 €/usuario/mes fijo (oficina, correo, disco y contraseñas; pagas por cada persona).",
      calcBxTitle: "bitXu Backup S3 (Hetzner Storage Box)",
      calcSaveTitle: "Ahorro Estimado con bitXu Cloud",
      calcPerUserSuffix: "/usuario/mes (est.)",
      calcBtPerUserSuffix: "/usuario/mes",
      calcTotalPrefix: "Total:",
      calcBtTotalPrefix: "Total licencias:",
      calcSavedSuffix: "ahorrados",
      calcGbNeededLbl: "Consumo total estimado",
      calcGbAvailLbl: "Espacio dedicado contratado",
      calcGbFreeLbl: "Espacio libre restante",
      calcSharedComputeLbl: "Solo backup S3 (0 € extra por usuario)",
      calcTeamNodeLbl: "Solo backup S3 (0 € extra por usuario)",
      calcUsablePerUserLbl: "disponibles por usuario",
      calcUsedLbl: "ocupado",
      calcBoxSuffix: "caja(s)",
      calcDisclaimer: "Cálculo honesto: solo capacidad S3 de backup externo (sin paquetes). Hetzner BX21 (5 TB 24 €), BX31 (10 TB 45 €), BX41 (20 TB 89 €). El software Bitxu autoalojado es gratis (ELv2).",
      packsTitle: "3 Packs de Soberanía instalables en un clic",
      packsLead: "Cada Pack valida CPU, RAM, disco y perfil de despliegue antes de instalarse.",
      topoTitle: "Un solo plano de control. Tres entornos independientes.",
      topoHome: "Solo Casa (*.bitxu.home)",
      topoVps: "Solo VPS Propio (*.empresa.es)",
      topoHybrid: "Híbrido Federado (Casa ↔ VPS / Anywhere)",
      replTitle: "Qué apagas y qué enciendes con bitXu",
      replLead: "Motores Open Source reales empaquetados como Módulos Bitxu con SSO unificado y namespaces aislados.",
      replThArea: "Ámbito",
      replThOss: "Motor Open Source",
      compTitle: "La Nube Big Tech vs. Ecosistema bitXu",
      compThDim: "Dimensión",
      compThBt: "Nube Tradicional (Big Tech)",
      compThBx: "Ecosistema bitXu",
      compRows: [
        ["Propiedad de los datos", "Alquilados y sujetos a cambios de precio", "100% tuyos en tu hardware, VPS o caja UE cifrada"],
        ["Privacidad", "Escaneo constante para perfilado y publicidad", "Cero espías. DNS interno + TLS + cifrado Zero-Knowledge"],
        ["Inteligencia Artificial", "Memoria cautiva; tus chats entrenan sus modelos", "Proveedores 0-retention + memoria propia MCP"],
        ["Escalabilidad", "Cuotas crecientes por usuario cada mes", "Prueba 2 GB + cajas 1:1 Hetzner 5/10/20 TB (4,45–4,80 €/TB)"],
        ["Resiliencia ante apagadas", "Todo cae si falla la nube o la fibra", "Bitxu local-first + Anywhere federado (*.is.bitxu.com)"]
      ],
      techTitle: "Bajo el capó (ingeniería transparente)",
      techH1: "Arquitectura Agnóstica de Destino",
      techP1: "Plano de control en Rust (bitxu-ctl), orquestación ligera K3s, Control de Requisitos antes de cada actualización, Sync Log Single-Writer por master_instance_id, cajas Hetzner UE y S3 SigV4 con cuotas estrictas y perfiles LLDAP+OIDC / Authentik.",
      techH2: "Despliegue VPS en 1 comando",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain empresa.es --pack pack-pime",
      footer: "bitXu.com — Crea tu contexto. Controla tus datos. Sé dueño de tu valor.",
      decimalSep: ",",
      moUnit: "€/mes",
      yrUnit: "€/año",
      savedFmt: "{amount} €/mes",
      mpEyebrow: "Marketplace de Hardware y Software · Coming Soon",
      mpTitle: "Servidores locales modulares y tarjetas de software certificadas",
      mpLead: "Los servicios recurrentes (como los backups S3 Hetzner de 5/10/20 TB) van separados del hardware. Aquí podrás comprar tu servidor local base y tarjetas preconfiguradas por bitXu y fabricantes de terceros: pinchar, encender y desconectarte.",
      mpLayerServices: "Capa 1 · Servicios recurrentes: Backups S3 Hetzner 5/10/20 TB",
      mpLayerHardware: "Capa 2 · Tarjetas Hardware + Software: Coming Soon",
      mpFilterAll: "Todo (8)",
      mpFilterServer: "Servidor local",
      mpFilterStorage: "Fotos y S3",
      mpFilterMedia: "Cine y música",
      mpFilterBusiness: "Empresa y Pyme",
      mpFilterAi: "IA local",
      mpComingSoon: "Coming Soon",
      mpReplacesLbl: "Sustituye:",
      mpHardwareLbl: "Perfil de hardware",
      mpMakerOfficial: "Hardware bitXu",
      mpMakerThirdParty: "Fabricante tercero",
      mpCardBtn: "Coming Soon · Vista previa",
      mpPartnerBadge: "Para fabricantes de software · Coming Soon",
      mpPartnerTitle: "Vende tu software preintegrado dentro de un servidor local Bitxu",
      mpPartnerDesc: "Facturación, nóminas, clínicas, multimedia o IA — sin diseñar placas ni asumir stock. Empaqueta tu módulo sobre un perfil certificado y permite a tus clientes enchufarlo directamente.",
      mpStep1: "Publica tu bitxu-module.json indicando el perfil certificado (Storage, Pyme, Media o IA/NPU).",
      mpStep2: "Ensambladores UE fabrican y flashean bajo pedido (marcado CE y garantía física incluidos).",
      mpStep3: "Reparto automático vía Stripe Connect: ensamblador + fabricante de software + comisión Bitxu.",
      mpPartnerNote: "Cero lock-in: aunque un fabricante cierre, el cliente conserva el hardware físico con Bitxu OS estándar."
    },
    fr: {
      docTitle: "bitXu.com — Créez votre contexte. Contrôlez vos données. Possédez votre valeur.",
      langAria: "Langue",
      navManifesto: "Pourquoi bitXu",
      navAudiences: "Pour qui",
      navRoadmap: "Feuille de route",
      navPricing: "Tarifs",
      navMarketplace: "Marketplace",
      navOnboarding: "Démarrer gratis",
      navOss: "Open Source",
      eyebrow: "Infrastructure de Contexte Souverain · Maison, VPS ou Cloud UE",
      h1: "Créez votre contexte. Contrôlez vos données. Possédez votre valeur.",
      heroSub: "Profitez des avantages du cloud sans payer le péage du contrôle. bitXu transforme les outils IA et cloud des Big Tech en simples utilitaires interchangeables : vos documents, souvenirs, modèles de données et mémoire IA restent 100% à vous.",
      ctaPrimary: "Commencer gratis (2 Go)",
      ctaSecondary: "Lire le manifeste",
      heroPill1: "0% pistage · 0% profilage pub",
      heroPill2: "2 Go gratuits · Sans carte",
      heroPill3: "Stockage UE · ELv2 téléchargeable",
      fxSovereign: "Souverain (bitXu)",
      fxCaptive: "Captif (Big Tech)",
      fxUnplug: "Débrancher les géants",
      fxSwap: "Changer de modèle IA",
      fxHint: "Cliquez sur un nœud pour gérer l'accès",
      fxCoreTitle: "VOTRE CONTEXTE",
      fxLivingRoom: "Salon",
      fxOrbitTags: ["Docs", "Données", "Mémoire", "Coffre"],
      fxPersonTitle: "VOUS",
      fxPersonSubCaptive: "5 contextes séparés",
      fxSiloPrefix: "Contexte",
      fxStatusSov: "100% à vous · {n} outil(s) connecté(s)",
      fxStatusSovZero: "100% à vous · Isolé",
      fxStatusCap: "5 contextes séparés sur vous",
      manEyebrow: "La plateforme qu'ils ne veulent pas que vous ayez",
      manTitle: "Reprenez la propriété face aux techno-oligarques.",
      manLead: "Aujourd'hui, Zuckerberg, Page, Musk, Altman et Amodei offrent des outils pratiques à un prix caché : ils capturent votre contexte, vendent vos données et contrôlent votre valeur. bitXu inverse le rapport. Votre contexte vit dans votre Noyau Souverain : leurs plateformes deviennent de simples outils interchangeables.",
      manPillNote: "→ De simples outils interchangeables",
      manC1H: "À quoi sert bitXu",
      manC1P: "Un Espace de Contexte Souverain actif 24/7 réunissant vos fichiers, e-mails, mots de passe, modèles de données et mémoire d'agents IA, sans jamais céder votre propriété.",
      manC2H: "Les avantages du cloud, sans le péage",
      manC2P: "Disponibilité continue, synchronisation mobile, stockage UE chiffré et apps en un clic, sans verrouillage par utilisateur ni hausses de prix silencieuses.",
      manC3H: "Vous commandez vos données",
      manC3P: "Commencez gratuitement avec 2 Go, évoluez avec une boîte dédiée Hetzner UE ou téléchargez le code ELv2 pour installer un Bitxu dans votre salon ou sur votre VPS.",
      whyEyebrow: "Pourquoi c'est gratuit · Pourquoi c'est différent",
      whyTitle: "Gratuit pour essayer — conçu pour rendre le cloud secondaire",
      whyLead: "Contrairement aux clouds qui vous attirent pour verrouiller vos fichiers, bitXu offre une sauvegarde S3 simple, s'installe sur votre propre serveur si vous maîtrisez la technique, préserve votre contexte quand vous changez de LLM ou de harness, et survit à toute déconnexion grâce au serveur local Plug & Play.",
      audEyebrow: "Conçu pour chaque échelle",
      audTitle: "Une fondation souveraine pour particuliers, indépendants et entreprises",
      audLead: "Que vous protégiez des photos de famille, des recherches clients ou toute une PME, vous possédez l'infrastructure et cessez de louer votre propre intelligence.",
      roadEyebrow: "Ce que nous préparons",
      roadTitle: "Votre entreprise sur serveur accessible et protection anti-pannes",
      roadLead: "La souveraineté dépasse la vie privée : votre activité continue même si les tarifs explosent, qu'un compte ferme ou que le réseau coupe.",
      obEyebrow: "Inscription & Onboarding · 4 étapes claires",
      obTitle: "Dans quel monde entrez-vous sur bitXu.com",
      obLead: "La souveraineté ne doit pas rester cachée en bas de page : avant de créer votre espace, tout est clair sur ce qui est gratuit, à vous et exportable.",
      obSteps: ["Le Pacte", "Espace & Voie", "Activation", "Prêt"],
      obS1Title: "1. Les 3 règles de Bitxu : Souveraineté du Contexte",
      obS1Sub: "Les modèles d'IA changent sans cesse, mais votre contexte — documents, modèles de données et mémoire d'agents — reste le vôtre pour toujours.",
      obP1Tag: "Vraie propriété",
      obP1H: "Souveraineté du Contexte",
      obP1P: "Un espace toujours actif pour vos documents, modèles de données et mémoire IA. Zéro pistage et zéro entraînement sur vos fichiers.",
      obP2Tag: "Auto-hébergeable",
      obP2H: "Code téléchargeable (ELv2)",
      obP2P: "Installez un Bitxu dans votre salon ou sur votre VPS quand vous voulez : téléchargement et usage gratuits sans dépendre de nous.",
      obP3Tag: "Honnête dès le jour 1",
      obP3H: "2 Go gratuits sans carte",
      obP3P: "Commencez sur notre serveur UE avec 2 Go offerts. Besoin de plus ? Choisissez une boîte Hetzner dédiée (1, 5, 10 ou 20 To) activée après paiement — ou connectez un Bitxu dans votre salon.",
      obEmailLbl: "Votre e-mail",
      obEmailPlaceholder: "vous@domaine.fr",
      obSlugLbl: "Nom de votre espace de contexte",
      obSlugPlaceholder: "ma-maison",
      obSlugPreviewPrefix: "Votre espace vivra sur :",
      obLicenseNote: "Transparence de licence : le cœur Bitxu est sous Elastic License 2.0 (ELv2, source-available). Libre de télécharger, modifier et auto-héberger pour usage personnel ou interne ; seule la revente en SaaS géré à des tiers est restreinte.",
      obErrEmail: "Veuillez saisir une adresse e-mail valide.",
      obErrSlug: "Choisissez un nom de 3 à 32 caractères (lettres, chiffres ou tirets).",
      obNext: "Étape suivante →",
      obBack: "← Retour",
      obFinish: "Créer mon Espace Souverain →",
      obCreating: "Provisionnement en cours…",
      obS2Title: "2. Votre espace et vos chemins d'évolution",
      obS2Sub: "Démarrez avec 2 Go gratuits, choisissez une boîte Hetzner UE dédiée (1, 5, 10 ou 20 To, trafic illimité) ou auto-hébergez sur un Bitxu dans votre salon / VPS.",
      obQuotaHead: "Offre gratuite incluse : 2 Go de contexte actif 24/7",
      obQuotaBadge: "0 €/mois · Sans carte",
      obQuotaMeta: "Notre serveur gère le calcul, la base de données et la mémoire MCP. Les offres payantes activent votre boîte dédiée Hetzner UE uniquement après paiement Stripe.",
      obPathFreeChip: "Recommandé pour débuter",
      obPathFreeH: "Offre Gratuite · Contexte",
      obPathFreePrice: "0 €/mois",
      obPathFreeP: "2 Go actifs 24/7 et 10 Go/mois de trafic. Idéal pour essayer ou relier un Bitxu dans votre salon.",
      obPathCloudChip: "Hetzner Storage Box · Backup seul",
      obPathCloudH: "Backup S3 externe (5 / 10 / 20 To)",
      obPathCloudPrice: "Dès 24 €/mois (5 To)",
      obPathCloudP: "Revente 1:1 Hetzner BX21/BX31/BX41 avec couche S3. Backups externes uniquement : vos apps restent actives en cas d'arrêt. Prépayé le 25 (5j de grâce).",
      obPathSelfChip: "0 € licence",
      obPathSelfH: "Auto-hébergement (Maison / VPS)",
      obPathSelfPrice: "0 € / votre disque",
      obPathSelfP: "Téléchargez Bitxu pour votre salon ou VPS. Capacité illimitée sur votre disque, fédérable avec l'offre gratuite.",
      obPlanSelectLbl: "Choisissez votre capacité backup Hetzner Storage Box (5 / 10 / 20 To, activée après paiement Stripe) :",
      obS3EuNote: "Backup S3 uniquement · fsn1 (DE) ou hel1 (FI) · Trafic illimité · 100 sous-comptes · RAID + checksums (hôte unique UE) · Facturé le 25 (5j de grâce).",
      obSelfhostH: "Déploiement souverain en 1 commande",
      obSelfhostP: "Exécutez le même plan de contrôle sur un Bitxu dans votre salon ou sur un VPS et reliez-le à votre pont gratuit de 2 Go.",
      obGithubBtn: "Télécharger le code sur GitHub (bitxu-com)",
      obS3Title: "3. Qu'éteignez-vous et qu'activez-vous aujourd'hui ?",
      obS3Sub: "Cochez les services Big Tech à remplacer. Nous recommandons le Pack adapté et affichons les 4 Modes de Résidence.",
      obRecPackLbl: "Pack Bitxu recommandé",
      obRecSpaceLbl: "Espace estimé",
      obRecSaveLbl: "Économie estimée vs Big Tech",
      obResTitle: "Vous décidez où vit chaque donnée (Modes de Résidence)",
      obResSub: "Changez le mode de résidence d'une application à tout moment sans perdre de données.",
      obS4Badge: "Espace prêt",
      obModeLive: "Provisionné via API (Pay-First · Hetzner UE)",
      obModePreview: "Aperçu local (API inaccessible depuis ce navigateur)",
      obS4Title: "4. Votre Espace de Contexte Souverain est prêt",
      obS4Sub: "Enregistrez votre clé Zero-Knowledge avant de continuer : générée uniquement dans votre navigateur, elle ne quitte jamais votre appareil.",
      obSumSpaceLbl: "Votre espace et quota",
      obSumQuotaFmt: "{used} / {total} Go · Trafic inclus : {egress} Go/mois",
      obSumQuotaUnlimitedFmt: "{used} / {total} · Trafic illimité (Hetzner UE)",
      obZkLbl: "Clé Zero-Knowledge (locale)",
      obZkChip: "Ne quitte jamais le navigateur",
      obZkWarn: "Générée par CSPRNG sur votre appareil. Bitxu ne peut ni lire vos sauvegardes ni récupérer cette clé.",
      obZkCopy: "Copier la clé",
      obZkCopied: "Clé copiée ✓",
      obZkDownload: "Télécharger .txt",
      obUpgradeBtn: "Souscrire / Modifier backup (Stripe)",
      obUpgradeFreeNote: "Essai gratuit (2 Go local). Ajoutez une boîte backup Hetzner quand vous voulez : 5 To (24 €), 10 To (45 €) ou 20 To (89 €).",
      obCheckoutCanceled: "Checkout annulé. Aucune Storage Box Hetzner commandée (risque zéro).",
      obCheckoutSuccess: "Paiement Stripe confirmé ! Déploiement de votre Storage Box Hetzner…",
      obPortalReturned: "Retour du Portail Stripe. Statut mis à jour.",
      obPortalSandbox: "Portail Stripe prêt (aperçu) : gérez cartes, TVA et résiliation une fois Stripe en ligne.",
      obGraceAlertFmt: "Paiement en attente — délai de 5 jours jusqu'au {deadline}. Mettez à jour votre carte sur le Portail Stripe. Vos apps locales restent 100% actives.",
      obNextChargeLbl: "Prochain prélèvement (le 25) :",
      obNoInvoices: "Aucune facture pour le moment.",
      obViewStripeBtn: "Voir / Payer sur Stripe",
      obDownloadPdfBtn: "Télécharger PDF",
      obInvoicesTitle: "Factures (téléchargement PDF)",
      obRefreshBillingBtn: "Actualiser statut & factures",
      obBillingRoleNote: "Backup S3 externe uniquement (aucune coupure de vos apps locales). Facturé le 25 ; 5 jours de grâce avant suppression auto Hetzner.",
      obBillingTitle: "Abonnement, facturation le 25 et factures",
      obPortalBtn: "Gérer carte & offre (Portail Stripe)",
      obLocationLbl: "Datacenter UE (Hetzner) :",
      obUpgradePending: "Création de la session Stripe…",
      obUpgradeSandbox: "Session prête (aperçu) : {plan} ({price}/mois). Activation automatique après paiement.",
      obDoneDownloadBtn: "Télécharger et installer sur mon serveur",
      obRestartBtn: "Recommencer",
      obCheckTitle: "Premières 3 étapes (< 5 min)",
      obCheck1: "Sauvegardez votre clé Zero-Knowledge hors du navigateur.",
      obCheck2: "Ajoutez votre premier document ou note à votre Espace Souverain.",
      obCheck3: "Connectez votre Agent Souverain via MCP ou fédérez un Bitxu dans votre salon.",
      pricingEyebrow: "Tarification UE transparente et linéaire",
      pricingTitle: "Tarif 1:1 Hetzner Storage Box backup — 5 / 10 / 20 To uniquement",
      pricingLead: "Essai 2 Go gratuit. Payez uniquement le stockage backup S3 utilisé — sans forfait ni coût par utilisateur. Prépayé le 25, 5 jours de grâce.",
      pricingCta: "Choisir cette offre",
      pricingFreeCta: "Commencer gratis",
      pricingCustomCta: "Planifier un cluster",
      pricingPerMo: "/mois",
      pricingSelfhostNote: "Zéro frais mensuels ? Téléchargez Bitxu (ELv2, source-available) et installez un Bitxu dans votre salon ou sur un VPS : 0 € de licence.",
      calcTitle: "Payez uniquement le backup — 5 / 10 / 20 To S3",
      calcSubtitle: "Sans forfait ni nœud supplémentaire. Compare les suites par utilisateur aux boîtes Hetzner (5, 10, 20 To).",
      calcLabel: "Utilisateurs estimés",
      calcGbLabel: "Consommation estimée par utilisateur",
      calcBtTitle: "Cloud Big Tech",
      calcBtNote: "20 €/utilisateur/mois fixe (bureautique, e-mail, drive et mots de passe).",
      calcBxTitle: "bitXu Backup S3 (Hetzner Storage Box)",
      calcSaveTitle: "Économie estimée avec bitXu Cloud",
      calcPerUserSuffix: "/utilisateur/mois (est.)",
      calcBtPerUserSuffix: "/utilisateur/mois",
      calcTotalPrefix: "Total :",
      calcBtTotalPrefix: "Total licences :",
      calcSavedSuffix: "économisés",
      calcGbNeededLbl: "Consommation totale estimée",
      calcGbAvailLbl: "Stockage dédié provisionné",
      calcGbFreeLbl: "Espace libre restant",
      calcSharedComputeLbl: "Backup S3 seul (0 € par utilisateur)",
      calcTeamNodeLbl: "Backup S3 seul (0 € par utilisateur)",
      calcUsablePerUserLbl: "utilisables par utilisateur",
      calcUsedLbl: "utilisé",
      calcBoxSuffix: "boîte(s)",
      calcDisclaimer: "Comparaison honnête : stockage backup S3 uniquement (sans forfait). Hetzner BX21 (5 To 24 €), BX31 (10 To 45 €), BX41 (20 To 89 €). Logiciel auto-hébergé gratuit (ELv2).",
      packsTitle: "3 Packs de Souveraineté en un clic",
      packsLead: "Chaque Pack vérifie CPU, RAM, stockage et profil avant déploiement.",
      topoTitle: "Un seul plan de contrôle. Trois topologies indépendantes.",
      topoHome: "Maison seule (*.bitxu.home)",
      topoVps: "VPS propre (*.entreprise.fr)",
      topoHybrid: "Hybride Fédéré (Maison ↔ VPS / Anywhere)",
      replTitle: "Ce que vous éteignez vs. ce que vous allumez",
      replLead: "De vrais moteurs Open Source isolés en Modules Bitxu avec SSO unifié.",
      replThArea: "Domaine",
      replThOss: "Moteur Open Source",
      compTitle: "Cloud Big Tech vs. Écosystème bitXu",
      compThDim: "Dimension",
      compThBt: "Cloud Traditionnel (Big Tech)",
      compThBx: "Écosystème bitXu",
      compRows: [
        ["Propriété des données", "Louées et soumises aux hausses de prix", "100% à vous sur matériel propre, VPS ou boîte UE chiffrée"],
        ["Confidentialité", "Analyse permanente pour la publicité", "Zéro traqueur. DNS interne + TLS + chiffrement Zero-Knowledge"],
        ["Intelligence Artificielle", "Mémoire captive ; vos chats entraînent leurs modèles", "Fournisseurs 0-rétention + mémoire MCP propre"],
        ["Évolutivité", "Abonnements croissants par siège", "Essai 2 Go + boîtes 1:1 Hetzner 5/10/20 To (4,45–4,80 €/To)"],
        ["Résilience aux pannes", "Tout s'arrête si le cloud ou la fibre coupe", "Bitxu local-first + Anywhere fédéré (*.is.bitxu.com)"]
      ],
      techTitle: "Sous le capot (ingénierie transparente)",
      techH1: "Architecture agnostique de destination",
      techP1: "Plan de contrôle Rust (bitxu-ctl), orchestration K3s légère, contrôle matériel pré-mise à jour, Sync Log Single-Writer, boîtes Hetzner UE et S3 SigV4 à quotas stricts, profils LLDAP+OIDC / Authentik.",
      techH2: "Déploiement VPS en 1 commande",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain entreprise.fr --pack pack-pime",
      footer: "bitXu.com — Créez votre contexte. Contrôlez vos données. Possédez votre valeur.",
      decimalSep: ",",
      moUnit: "€/mois",
      yrUnit: "€/an",
      savedFmt: "{amount} €/mois",
      mpEyebrow: "Marketplace Matériel & Logiciel · Coming Soon",
      mpTitle: "Serveurs locaux modulaires et cartes logicielles certifiées",
      mpLead: "Les services récurrents (sauvegardes S3 Hetzner 5/10/20 To) restent séparés du matériel. Achetez ici votre serveur local et des cartes préconfigurées par bitXu et des éditeurs tiers.",
      mpLayerServices: "Couche 1 · Services récurrents : Backups S3 Hetzner 5/10/20 To",
      mpLayerHardware: "Couche 2 · Cartes Matériel + Logiciel : Coming Soon",
      mpFilterAll: "Tout (8)",
      mpFilterServer: "Serveur local",
      mpFilterStorage: "Photos & S3",
      mpFilterMedia: "Films & Musique",
      mpFilterBusiness: "Pro & PME",
      mpFilterAi: "IA locale",
      mpComingSoon: "Coming Soon",
      mpReplacesLbl: "Remplace :",
      mpHardwareLbl: "Profil matériel",
      mpMakerOfficial: "Matériel bitXu",
      mpMakerThirdParty: "Éditeur tiers",
      mpCardBtn: "Coming Soon · Aperçu",
      mpPartnerBadge: "Pour éditeurs logiciels · Coming Soon",
      mpPartnerTitle: "Vendez votre logiciel préintégré dans un serveur local Bitxu",
      mpPartnerDesc: "Facturation, paie, média ou IA — sans concevoir de PCB ni gérer de stock. Emballez votre module sur un profil certifié prêt à brancher.",
      mpStep1: "Publiez votre bitxu-module.json ciblant un profil certifié (Stockage, PME, Média ou IA/NPU).",
      mpStep2: "Des assembleurs UE fabriquent et flashent à la commande (CE et garantie inclus).",
      mpStep3: "Répartition automatique Stripe Connect : assembleur + éditeur + frais Bitxu.",
      mpPartnerNote: "Zéro verrouillage : même si un éditeur disparaît, le matériel reste vôtre sous Bitxu OS ouvert."
    },
    pt: {
      docTitle: "bitXu.com — Crie o seu contexto. Controle os seus dados. Possua o seu valor.",
      langAria: "Idioma",
      navManifesto: "Porquê bitXu",
      navAudiences: "Para quem",
      navRoadmap: "Roteiro",
      navPricing: "Preços",
      navMarketplace: "Marketplace",
      navOnboarding: "Começar grátis",
      navOss: "Open Source",
      eyebrow: "Infraestrutura de Contexto Soberano · Casa, VPS ou Nuvem UE",
      h1: "Crie o seu contexto. Controle os seus dados. Seja dono do seu valor.",
      heroSub: "Aproveite as vantagens da nuvem sem pagar o pedágio do controlo. A bitXu transforma as ferramentas de IA e nuvem das Big Tech em simples utilitários intercambiáveis: os seus documentos, memórias, modelos de dados e contexto de IA continuam 100% seus.",
      ctaPrimary: "Começar grátis (2 GB)",
      ctaSecondary: "Ler o manifesto",
      heroPill1: "0% rastreio · 0% perfilamento",
      heroPill2: "2 GB grátis · Sem cartão",
      heroPill3: "Armazenamento UE · ELv2 descarregável",
      fxSovereign: "Soberano (bitXu)",
      fxCaptive: "Cativo (Big Tech)",
      fxUnplug: "Desligar oligarcas",
      fxSwap: "Trocar modelo IA",
      fxHint: "Clique num nó para alternar acesso",
      fxCoreTitle: "O SEU CONTEXTO",
      fxLivingRoom: "Sala",
      fxOrbitTags: ["Docs", "Dados", "Memória", "Cofre"],
      fxPersonTitle: "VOCÊ",
      fxPersonSubCaptive: "5 contextos separados",
      fxSiloPrefix: "Contexto",
      fxStatusSov: "100% Seu · {n} ferramenta(s) ligada(s)",
      fxStatusSovZero: "100% Seu · Isolado",
      fxStatusCap: "5 contextos separados sobre você",
      manEyebrow: "A plataforma que não querem que tenha",
      manTitle: "Recupere a propriedade face aos tecnoligarcas.",
      manLead: "Hoje, Zuckerberg, Page, Musk, Altman e Amodei dão comodidade a um preço oculto: capturam o seu contexto, vendem os seus dados e controlam o seu valor. A bitXu inverte o jogo. O seu contexto vive no seu Núcleo Soberano: as plataformas deles são apenas ferramentas intercambiáveis.",
      manPillNote: "→ Apenas ferramentas intercambiáveis",
      manC1H: "Para que serve a bitXu",
      manC1P: "Um Espaço de Contexto Soberano sempre ativo onde vivem os seus ficheiros, correio, senhas, modelos de dados e memória de agentes de IA, sem abdicar da propriedade.",
      manC2H: "Vantagens da nuvem, zero pedágio",
      manC2P: "Disponibilidade 24/7, sincronização móvel, armazenamento encriptado na UE e apps num clique, sem taxas por utilizador nem aumentos silenciosos.",
      manC3H: "Manda você nos seus dados",
      manC3P: "Comece grátis com 2 GB, escale com caixas dedicadas Hetzner UE ou descarregue o código ELv2 para instalar um Bitxu na sua sala ou no seu VPS.",
      whyEyebrow: "Por que é grátis · Por que é diferente",
      whyTitle: "Grátis para experimentar — feito para tornar a nuvem secundária",
      whyLead: "Ao contrário das nuvens que oferecem espaço para aprisionar os seus ficheiros, a bitXu dá backups S3 simples, permite instalar no seu próprio servidor se souber, preserva o seu contexto ao trocar de LLM ou harness, e com um servidor local Plug & Play sobrevive a qualquer desconexão.",
      audEyebrow: "Feito para cada escala",
      audTitle: "Uma base soberana para particulares, profissionais e negócios",
      audLead: "Quer proteja fotos de família, conhecimento profissional ou uma empresa inteira, a infraestrutura é sua e deixa de pagar renda pelo seu próprio valor.",
      roadEyebrow: "O que estamos a preparar",
      roadTitle: "O seu negócio num servidor low-cost e proteção contra apagões",
      roadLead: "Soberania é mais do que privacidade: significa continuar a funcionar mesmo quando os preços sobem, contas fecham ou a rede cai.",
      obEyebrow: "Registo e Onboarding · 4 passos claros",
      obTitle: "Em que mundo entra ao registar-se em bitXu.com",
      obLead: "A soberania não deve estar escondida em notas legais: antes de criar o seu espaço fica claro o que é seu, o que é gratuito e como levá-lo para casa.",
      obSteps: ["O Pacto", "Espaço e Via", "O que ativa", "Espaço pronto"],
      obS1Title: "1. As 3 regras da Bitxu: Soberania do Contexto",
      obS1Sub: "Os modelos de IA mudam a cada poucos meses, mas o seu contexto — documentos, modelos de dados e memória de agentes — permanece seu para sempre.",
      obP1Tag: "Propriedade real",
      obP1H: "Soberania do Contexto",
      obP1P: "Um espaço sempre ligado com os seus documentos, modelos de dados e memória de agentes. Zero rastreio e zero treino de modelos alheios.",
      obP2Tag: "Auto-hospedável",
      obP2H: "Código descarregável (ELv2)",
      obP2P: "Quando quiser instalar um Bitxu na sua sala ou num VPS próprio, descarregue e execute grátis sem depender de nós.",
      obP3Tag: "Honesto desde o dia 1",
      obP3H: "2 GB grátis sem cartão",
      obP3P: "Comece hoje no nosso servidor UE com 2 GB gratuitos. Precisa de mais? Escolha uma caixa Hetzner dedicada (1, 5, 10 ou 20 TB) ativada após pagamento — ou ligue um Bitxu na sua sala.",
      obEmailLbl: "O seu e-mail",
      obEmailPlaceholder: "voce@dominio.pt",
      obSlugLbl: "Nome do seu espaço de contexto",
      obSlugPlaceholder: "a-minha-casa",
      obSlugPreviewPrefix: "O seu espaço viverá em:",
      obLicenseNote: "Transparência de licença: o núcleo Bitxu é publicado sob Elastic License 2.0 (ELv2, source-available). Pode descarregar, modificar e auto-hospedar grátis para uso pessoal ou interno; apenas revender como SaaS gerido a terceiros é restrito.",
      obErrEmail: "Introduza um endereço de e-mail válido.",
      obErrSlug: "Escolha um nome entre 3 e 32 caracteres (letras, números ou hífenes).",
      obNext: "Passo seguinte →",
      obBack: "← Voltar",
      obFinish: "Criar o meu Espaço Soberano →",
      obCreating: "A provisionar espaço…",
      obS2Title: "2. O seu espaço e caminhos de crescimento",
      obS2Sub: "Comece grátis com 2 GB, encomende uma caixa dedicada Hetzner UE (1, 5, 10 ou 20 TB, tráfego ilimitado) ou auto-hospede num Bitxu na sua sala / VPS.",
      obQuotaHead: "Plano gratuito incluído: 2 GB de contexto sempre ligado",
      obQuotaBadge: "0 €/mês · Sem cartão",
      obQuotaMeta: "O nosso servidor trata do cálculo, base de dados e memória MCP. Os planos pagos criam a sua caixa dedicada Hetzner UE apenas após confirmação Stripe.",
      obPathFreeChip: "Recomendado para começar",
      obPathFreeH: "Plano Gratuito · Contexto",
      obPathFreePrice: "0 €/mês",
      obPathFreeP: "2 GB sempre ligados e 10 GB/mês de tráfego. Ideal para testar ou servir de ponte quando instala um Bitxu na sua sala.",
      obPathCloudChip: "Hetzner Storage Box · Só backup",
      obPathCloudH: "Backup S3 externo (5 / 10 / 20 TB)",
      obPathCloudPrice: "Desde 24 €/mês (5 TB)",
      obPathCloudP: "Revenda 1:1 Hetzner BX21/BX31/BX41 com camada S3. Apenas backups externos: as suas apps continuam ativas se cancelar. Cobrança dia 25 (5 dias).",
      obPathSelfChip: "0 € licença",
      obPathSelfH: "Auto-hospedagem (Casa / VPS)",
      obPathSelfPrice: "0 € / o seu disco",
      obPathSelfP: "Descarregue Bitxu para instalar na sua sala ou VPS próprio. Capacidade ilimitada no seu disco, federável com o plano gratuito.",
      obPlanSelectLbl: "Escolha a capacidade backup Hetzner Storage Box (5 / 10 / 20 TB, ativada após pagamento Stripe):",
      obS3EuNote: "Apenas backup S3 · fsn1 (DE) ou hel1 (FI) · Tráfego ilimitado · 100 subcontas · RAID + checksums (host único UE) · Dia 25 (5 dias de tolerância).",
      obSelfhostH: "Implementação soberana num comando",
      obSelfhostP: "Execute o mesmo plano de controlo quando instala um Bitxu na sua sala ou num VPS e federe com os seus 2 GB gratuitos.",
      obGithubBtn: "Descarregar código no GitHub (bitxu-com)",
      obS3Title: "3. O que desliga e o que ativa hoje?",
      obS3Sub: "Marque os serviços Big Tech a substituir. Recomendamos o Pack certo e mostramos os 4 Modos de Residência.",
      obRecPackLbl: "Pack Bitxu recomendado",
      obRecSpaceLbl: "Espaço estimado",
      obRecSaveLbl: "Poupança estimada vs Big Tech",
      obResTitle: "Você decide onde vive cada dado (Modos de Residência)",
      obResSub: "Altere o modo de residência de qualquer app a qualquer momento sem perder dados.",
      obS4Badge: "Espaço pronto",
      obModeLive: "Provisionado via API (Pay-First · Hetzner UE)",
      obModePreview: "Pré-visualização local (API indisponível neste navegador)",
      obS4Title: "4. O seu Espaço de Contexto Soberano está pronto",
      obS4Sub: "Guarde a sua chave Zero-Knowledge antes de continuar: é gerada apenas no seu navegador e nunca sai do dispositivo.",
      obSumSpaceLbl: "O seu espaço e quota",
      obSumQuotaFmt: "{used} / {total} GB · Tráfego incluído: {egress} GB/mês",
      obSumQuotaUnlimitedFmt: "{used} / {total} · Tráfego ilimitado (Hetzner UE)",
      obZkLbl: "Chave Zero-Knowledge (local)",
      obZkChip: "Nunca sai do navegador",
      obZkWarn: "Gerada com CSPRNG no seu dispositivo. A Bitxu não consegue ler backups nem recuperar esta chave.",
      obZkCopy: "Copiar chave",
      obZkCopied: "Chave copiada ✓",
      obZkDownload: "Descarregar .txt",
      obUpgradeBtn: "Subscrever / Alterar backup (Stripe)",
      obUpgradeFreeNote: "Está no teste gratuito (2 GB local). Adicione backup Hetzner quando quiser: 5 TB (24 €), 10 TB (45 €) ou 20 TB (89 €).",
      obCheckoutCanceled: "Checkout cancelado. Nenhuma caixa Hetzner criada (risco zero).",
      obCheckoutSuccess: "Pagamento Stripe confirmado! A ativar Hetzner Storage Box…",
      obPortalReturned: "Regressou do Portal Stripe. Estado atualizado.",
      obPortalSandbox: "Portal Stripe pronto (pré-visualização).",
      obGraceAlertFmt: "Pagamento pendente — 5 dias de tolerância até {deadline}. Atualize o cartão no Portal Stripe. As suas apps locais continuam 100% ativas.",
      obNextChargeLbl: "Próxima cobrança (dia 25):",
      obNoInvoices: "Ainda sem faturas.",
      obViewStripeBtn: "Ver / Pagar no Stripe",
      obDownloadPdfBtn: "Descarregar PDF",
      obInvoicesTitle: "Faturas (download PDF)",
      obRefreshBillingBtn: "Atualizar estado e faturas",
      obBillingRoleNote: "Apenas backup S3 externo (zero paragem nas suas apps locais). Cobrança dia 25; 5 dias antes da remoção auto Hetzner.",
      obBillingTitle: "Subscrição, cobrança dia 25 e faturas",
      obPortalBtn: "Gerir cartão e plano (Portal Stripe)",
      obLocationLbl: "Localização UE (Hetzner):",
      obUpgradePending: "A criar sessão Stripe Checkout…",
      obUpgradeSandbox: "Sessão pronta (pré-visualização): {plan} ({price}/mês). A caixa ativa automaticamente após pagamento.",
      obDoneDownloadBtn: "Descarregar e instalar no meu servidor",
      obRestartBtn: "Recomeçar",
      obCheckTitle: "Primeiros 3 passos (< 5 min)",
      obCheck1: "Guarde a chave Zero-Knowledge fora do navegador.",
      obCheck2: "Envie o primeiro documento ou nota para o seu Espaço Soberano.",
      obCheck3: "Ligue o seu Agente Soberano via MCP ou federe um Bitxu na sua sala.",
      pricingEyebrow: "Preços UE transparentes e lineares",
      pricingTitle: "Preço 1:1 Hetzner Storage Box backup — só 5 / 10 / 20 TB",
      pricingLead: "Teste grátis (2 GB). Pague apenas pelo backup S3 utilizado — sem pacotes nem taxas por utilizador. Cobrança dia 25 com 5 dias de tolerância.",
      pricingCta: "Escolher este plano",
      pricingFreeCta: "Começar grátis",
      pricingCustomCta: "Planear cluster",
      pricingPerMo: "/mês",
      pricingSelfhostNote: "Prefere zero mensalidades? Descarregue Bitxu (ELv2, source-available) e instale um Bitxu na sua sala ou VPS próprio: 0 € de licença.",
      calcTitle: "Pague apenas pelo backup — 5 / 10 / 20 TB S3",
      calcSubtitle: "Sem pacotes nem nós extra. Compara licenças por utilizador com caixas Hetzner (5, 10, 20 TB).",
      calcLabel: "Utilizadores estimados",
      calcGbLabel: "Consumo estimado por utilizador",
      calcBtTitle: "Nuvem Big Tech",
      calcBtNote: "20 €/utilizador/mês fixo (escritório, e-mail, drive e palavras-passe).",
      calcBxTitle: "bitXu Backup S3 (Hetzner Storage Box)",
      calcSaveTitle: "Poupança estimada com bitXu Cloud",
      calcPerUserSuffix: "/utilizador/mês (est.)",
      calcBtPerUserSuffix: "/utilizador/mês",
      calcTotalPrefix: "Total:",
      calcBtTotalPrefix: "Total licenças:",
      calcSavedSuffix: "poupados",
      calcGbNeededLbl: "Consumo total estimado",
      calcGbAvailLbl: "Espaço dedicado contratado",
      calcGbFreeLbl: "Espaço livre restante",
      calcSharedComputeLbl: "Só backup S3 (0 € extra por utilizador)",
      calcTeamNodeLbl: "Só backup S3 (0 € extra por utilizador)",
      calcUsablePerUserLbl: "disponíveis por utilizador",
      calcUsedLbl: "usado",
      calcBoxSuffix: "caixa(s)",
      calcDisclaimer: "Cálculo honesto: apenas backup S3 externo (sem pacotes). Hetzner BX21 (5 TB 24 €), BX31 (10 TB 45 €), BX41 (20 TB 89 €). Software autoalojado gratuito (ELv2).",
      packsTitle: "3 Packs de Soberania num clique",
      packsLead: "Cada Pack valida CPU, RAM, disco e perfil antes de instalar.",
      topoTitle: "Um só plano de controlo. Três topologias independentes.",
      topoHome: "Apenas Casa (*.bitxu.home)",
      topoVps: "Apenas VPS próprio (*.empresa.pt)",
      topoHybrid: "Híbrido Federado (Casa ↔ VPS / Anywhere)",
      replTitle: "O que desliga vs. o que liga",
      replLead: "Motores Open Source reais empacotados como Módulos Bitxu com SSO unificado.",
      replThArea: "Domínio",
      replThOss: "Motor Open Source",
      compTitle: "Nuvem Big Tech vs. Ecossistema bitXu",
      compThDim: "Dimensão",
      compThBt: "Nuvem Tradicional (Big Tech)",
      compThBx: "Ecossistema bitXu",
      compRows: [
        ["Propriedade dos dados", "Alugados e sujeitos a aumentos", "100% seus no seu hardware, VPS ou caixa UE encriptada"],
        ["Privacidade", "Varredura contínua para perfil e anúncios", "Zero rastreadores. DNS interno + TLS + Zero-Knowledge"],
        ["Inteligência Artificial", "Memória cativa; os chats treinam modelos alheios", "Fornecedores 0-retention + memória MCP própria"],
        ["Escalabilidade", "Assinaturas mensais cada vez mais caras", "Teste 2 GB + caixas 1:1 Hetzner 5/10/20 TB (4,45–4,80 €/TB)"],
        ["Resiliência a apagões", "Tudo para se a nuvem ou fibra falhar", "Bitxu local-first + Anywhere federado (*.is.bitxu.com)"]
      ],
      techTitle: "Por baixo do capô (engenharia transparente)",
      techH1: "Arquitetura Agnóstica de Destino",
      techP1: "Plano de controlo em Rust (bitxu-ctl), K3s leve, Hardware Gate, Sync Log Single-Writer, caixas Hetzner UE e S3 SigV4 com quotas rígidas, perfis LLDAP+OIDC / Authentik.",
      techH2: "Implementação VPS em 1 comando",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain empresa.pt --pack pack-pime",
      footer: "bitXu.com — Crie o seu contexto. Controle os seus dados. Seja dono do seu valor.",
      decimalSep: ",",
      moUnit: "€/mês",
      yrUnit: "€/ano",
      savedFmt: "{amount} €/mês",
      mpEyebrow: "Marketplace de Hardware e Software · Coming Soon",
      mpTitle: "Servidores locais modulares e cartões de software certificados",
      mpLead: "Os serviços recorrentes (backups S3 Hetzner 5/10/20 TB) ficam separados do hardware. Aqui poderá comprar o servidor local base e cartões pré-configurados da bitXu e de fabricantes terceiros.",
      mpLayerServices: "Camada 1 · Serviços recorrentes: Backups S3 Hetzner 5/10/20 TB",
      mpLayerHardware: "Camada 2 · Cartões Hardware + Software: Coming Soon",
      mpFilterAll: "Tudo (8)",
      mpFilterServer: "Servidor local",
      mpFilterStorage: "Fotos e S3",
      mpFilterMedia: "Filmes e Música",
      mpFilterBusiness: "Negócio e PME",
      mpFilterAi: "IA local",
      mpComingSoon: "Coming Soon",
      mpReplacesLbl: "Substitui:",
      mpHardwareLbl: "Perfil de hardware",
      mpMakerOfficial: "Hardware bitXu",
      mpMakerThirdParty: "Fabricante terceiro",
      mpCardBtn: "Coming Soon · Pré-visualização",
      mpPartnerBadge: "Para fabricantes de software · Coming Soon",
      mpPartnerTitle: "Venda o seu software pré-integrado dentro de um servidor local Bitxu",
      mpPartnerDesc: "Faturação, salários, multimédia ou IA — sem desenhar placas nem gerir stock. Empacote o seu módulo num perfil certificado.",
      mpStep1: "Publique o bitxu-module.json para um perfil certificado (Storage, PME, Media ou IA/NPU).",
      mpStep2: "Montadores UE produzem e gravam sob encomenda (CE e garantia física incluídos).",
      mpStep3: "Divisão automática via Stripe Connect: hardware + fabricante de software + taxa Bitxu.",
      mpPartnerNote: "Zero lock-in: mesmo que um fornecedor feche, o equipamento físico continua seu com Bitxu OS aberto."
    },
    de: {
      docTitle: "bitXu.com — Erstelle deinen Kontext. Kontrolliere deine Daten. Besitze deinen Wert.",
      langAria: "Sprache",
      navManifesto: "Warum bitXu",
      navAudiences: "Für wen",
      navRoadmap: "Roadmap",
      navPricing: "Preise",
      navMarketplace: "Marktplatz",
      navOnboarding: "Gratis starten",
      navOss: "Open Source",
      eyebrow: "Souveräne Kontext-Infrastruktur · Zuhause, VPS oder EU-Cloud",
      h1: "Erstelle deinen Kontext. Kontrolliere deine Daten. Besitze deinen Wert.",
      heroSub: "Nutze alle Vorteile der Cloud, ohne den Zoll der Kontrolle zu zahlen. bitXu macht die KI- und Cloud-Plattformen von Big Tech zu austauschbaren Werkzeugen — deine Dokumente, Erinnerungen, Datenmodelle und dein KI-Kontext bleiben zu 100% dir.",
      ctaPrimary: "Gratis starten (2 GB)",
      ctaSecondary: "Manifest lesen",
      heroPill1: "0% Tracking · 0% Werbeprofile",
      heroPill2: "2 GB gratis · Ohne Kreditkarte",
      heroPill3: "EU-Speicher · ELv2 zum Download",
      fxSovereign: "Souverän (bitXu)",
      fxCaptive: "Gefangen (Big Tech)",
      fxUnplug: "Oligarchen trennen",
      fxSwap: "KI-Modell wechseln",
      fxHint: "Knoten anklicken, um Zugriff umzuschalten",
      fxCoreTitle: "DEIN KONTEXT",
      fxLivingRoom: "Wohnzimmer",
      fxOrbitTags: ["Docs", "Daten", "Speicher", "Tresor"],
      fxPersonTitle: "DU",
      fxPersonSubCaptive: "5 getrennte Kontexte",
      fxSiloPrefix: "Kontext",
      fxStatusSov: "100% Deins · {n} Tool(s) verbunden",
      fxStatusSovZero: "100% Deins · Entkoppelt",
      fxStatusCap: "5 getrennte Kontexte über dich",
      manEyebrow: "Die Plattform, die sie dir nicht gönnen",
      manTitle: "Hol dir dein Eigentum von den Tech-Oligarchen zurück.",
      manLead: "Heute bieten Zuckerberg, Page, Musk, Altman und Amodei bequeme Tools zu einem versteckten Preis: Sie vereinnahmen deinen Kontext, verkaufen deine Daten und kontrollieren deinen Wert. bitXu dreht das um. Dein Kontext liegt in deinem souveränen Kern — ihre Plattformen sind nur austauschbare Werkzeuge.",
      manPillNote: "→ Nur austauschbare Werkzeuge",
      manC1H: "Wofür bitXu da ist",
      manC1P: "Ein immer erreichbarer souveräner Kontextraum für deine Dateien, E-Mails, Passwörter, Datenmodelle und deinen KI-Agentenspeicher — überall abrufbar, ohne Eigentum abzugeben.",
      manC2H: "Cloud-Komfort, null Kontrollgebühr",
      manC2P: "24/7-Verfügbarkeit, mobile Synchronisierung, verschlüsselter EU-Speicher und Ein-Klick-Apps — ohne Pro-Kopf-Lock-in oder stille Preiserhöhungen.",
      manC3H: "Du bestimmst über deine Daten",
      manC3P: "Starte gratis mit 2 GB, skaliere mit dedizierten Hetzner-EU-Boxen oder lade den ELv2-Code herunter und betreibe ein Bitxu im Wohnzimmer oder auf deinem eigenen VPS.",
      whyEyebrow: "Warum gratis · Warum anders",
      whyTitle: "Gratis zum Testen — gebaut, um die Cloud zweitrangig zu machen",
      whyLead: "Anders als Clouds, die dich locken und einsperren, bietet bitXu einfache S3-Backups oder die Selbstinstallation auf deinem eigenen Server, bewahrt deinen Kontext beim Wechsel von LLM und Agent-Harness und übersteht mit einem lokalen Plug-&-Play-Server jede Trennung.",
      audEyebrow: "Für jede Größe gemacht",
      audTitle: "Ein souveränes Fundament für Privatpersonen, Profis und Unternehmen",
      audLead: "Ob Familienfotos, Kundenwissen oder ein ganzes Unternehmen: die Infrastruktur gehört dir — Schluss mit endloser Miete für deine eigene Intelligenz.",
      roadEyebrow: "Was wir als Nächstes bauen",
      roadTitle: "Dein Unternehmen auf günstigem Server & Ausfallschutz",
      roadLead: "Souveränität heißt mehr als Datenschutz: Du bleibst arbeitsfähig, selbst wenn Preise steigen, Konten gesperrt werden oder das Netz ausfällt.",
      obEyebrow: "Anmeldung & Onboarding · 4 klare Schritte",
      obTitle: "In welche Welt du bei bitXu.com eintrittst",
      obLead: "Souveränität gehört nicht ins Kleingedruckte: Vor dem Start weißt du genau, was dir gehört, was gratis ist und wie du alles jederzeit mitnimmst.",
      obSteps: ["Der Pakt", "Raum & Weg", "Was du aktivierst", "Bereit"],
      obS1Title: "1. Die 3 Regeln von Bitxu: Kontext-Souveränität",
      obS1Sub: "KI-Modelle ändern sich alle paar Monate — dein Kontext aus Dokumenten, Datenmodellen und Agenten-Speicher bleibt für immer dein Eigentum.",
      obP1Tag: "Echtes Eigentum",
      obP1H: "Kontext-Souveränität",
      obP1P: "Ein immer erreichbarer Raum für deine Dokumente, Datenmodelle und KI-Erinnerung. Null Tracking, null Training fremder Modelle.",
      obP2Tag: "Selbst hostbar",
      obP2H: "Downloadbarer Code (ELv2)",
      obP2P: "Wenn du morgen ein Bitxu im Wohnzimmer oder auf einem eigenen VPS betreiben willst, lade ihn gratis herunter — unabhängig von uns.",
      obP3Tag: "Ehrlich ab Tag 1",
      obP3H: "2 GB gratis ohne Kreditkarte",
      obP3P: "Starte sofort auf unserem EU-Server mit 2 GB gratis. Mehr Platz? Wähle eine Hetzner-Box (1, 5, 10 oder 20 TB) mit Auto-Start nach Zahlung — oder verbinde ein Bitxu im Wohnzimmer.",
      obEmailLbl: "Deine E-Mail",
      obEmailPlaceholder: "du@domain.de",
      obSlugLbl: "Name deines Kontextraums",
      obSlugPlaceholder: "mein-zuhause",
      obSlugPreviewPrefix: "Dein Raum liegt unter:",
      obLicenseNote: "Lizenz-Transparenz: Der Bitxu-Kern erscheint unter Elastic License 2.0 (ELv2, source-available). Kostenlos nutzbar, anpassbar und selbst hostbar für private und interne Zwecke; nur der Weiterverkauf als gemanagtes SaaS ist eingeschränkt.",
      obErrEmail: "Bitte gib eine gültige E-Mail-Adresse ein.",
      obErrSlug: "Wähle einen Namen mit 3 bis 32 Zeichen (Buchstaben, Zahlen oder Bindestriche).",
      obNext: "Nächster Schritt →",
      obBack: "← Zurück",
      obFinish: "Meinen souveränen Raum erstellen →",
      obCreating: "Raum wird bereitgestellt…",
      obS2Title: "2. Dein Raum und deine Wachstumswege",
      obS2Sub: "Starte gratis mit 2 GB, buche eine dedizierte Hetzner-EU-Box (1, 5, 10 oder 20 TB, unbegrenzter Traffic) oder hoste selbst auf einem Bitxu im Wohnzimmer / VPS.",
      obQuotaHead: "Gratis-Tarif inklusive: 2 GB 24/7-Kontextraum",
      obQuotaBadge: "0 €/Monat · Ohne Karte",
      obQuotaMeta: "Unser Server übernimmt Rechenleistung, Datenbank und MCP-Speicher. Bezahlte Tarife stellen deine eigene Hetzner-EU-Box erst nach bestätigter Stripe-Zahlung bereit.",
      obPathFreeChip: "Ideal für den Start",
      obPathFreeH: "Gratis-Tarif · Kontext",
      obPathFreePrice: "0 €/Monat",
      obPathFreeP: "2 GB rund um die Uhr und 10 GB/Monat Traffic. Ideal zum Testen oder als Brücke für dein Bitxu im Wohnzimmer.",
      obPathCloudChip: "Hetzner Storage Box · Nur Backup",
      obPathCloudH: "Externes Backup S3 (5 / 10 / 20 TB)",
      obPathCloudPrice: "Ab 24 €/Monat (5 TB)",
      obPathCloudP: "1:1 Hetzner BX21/BX31/BX41 mit S3-Schicht. Nur externe Backups: lokale Apps bleiben bei Kündigung online. Abrechnung am 25. (5 Tage Frist).",
      obPathSelfChip: "0 € Lizenz",
      obPathSelfH: "Self-Hosting (Zuhause / VPS)",
      obPathSelfPrice: "0 € / eigene Platte",
      obPathSelfP: "Lade Bitxu für dein Wohnzimmer oder deinen VPS herunter. Unbegrenzter lokaler Speicher, koppelbar mit dem Gratis-Tarif.",
      obPlanSelectLbl: "Hetzner Storage Box Backup-Kapazität wählen (5 / 10 / 20 TB, Start nach Stripe-Zahlung):",
      obS3EuNote: "Nur Backup-S3 · fsn1 (DE) oder hel1 (FI) · Unbegrenzter Traffic · 100 Unterkonten · RAID + Prüfsummen (1 EU-Host) · Abrechnung am 25. (5 Tage Frist).",
      obSelfhostH: "Souveränes Setup mit 1 Befehl",
      obSelfhostP: "Betreibe exakt dieselbe Steuerungsebene auf deinem Bitxu im Wohnzimmer oder VPS und kopple sie mit deinem 2-GB-Gratis-Kontext.",
      obGithubBtn: "Quellcode auf GitHub laden (bitxu-com)",
      obS3Title: "3. Was schaltest du ab, was aktivierst du heute?",
      obS3Sub: "Markiere Big-Tech-Dienste, die du ersetzen willst. Wir empfehlen das passende Paket und zeigen alle 4 Residenz-Modi.",
      obRecPackLbl: "Empfohlenes Bitxu-Paket",
      obRecSpaceLbl: "Geschätzter Platz",
      obRecSaveLbl: "Geschätzte Ersparnis vs. Big Tech",
      obResTitle: "Du entscheidest, wo jede Datei liegt (Residenz-Modi)",
      obResSub: "Wechsle den Modus jeder App jederzeit ohne Datenverlust.",
      obS4Badge: "Raum bereit",
      obModeLive: "Über API bereitgestellt (Pay-First · Hetzner EU)",
      obModePreview: "Lokale Vorschau (API aus diesem Browser nicht erreichbar)",
      obS4Title: "4. Dein souveräner Kontextraum ist bereit",
      obS4Sub: "Speichere deinen Zero-Knowledge-Wiederherstellungsschlüssel: Er entsteht nur in deinem Browser und verlässt nie dein Gerät.",
      obSumSpaceLbl: "Dein Raum & Kontingent",
      obSumQuotaFmt: "{used} / {total} GB · Traffic inkl.: {egress} GB/Monat",
      obSumQuotaUnlimitedFmt: "{used} / {total} · Unbegrenzter Traffic (Hetzner EU)",
      obZkLbl: "Zero-Knowledge-Schlüssel (lokal)",
      obZkChip: "Verlässt den Browser nie",
      obZkWarn: "Per CSPRNG lokal erzeugt. Bei Verlust kann Bitxu weder Backups lesen noch den Schlüssel ersetzen.",
      obZkCopy: "Schlüssel kopieren",
      obZkCopied: "Kopiert ✓",
      obZkDownload: ".txt herunterladen",
      obUpgradeBtn: "Backup buchen / ändern (Stripe)",
      obUpgradeFreeNote: "Du nutzt den Gratis-Test (2 GB lokal). Buche jederzeit Backup-Speicher: 5 TB (24 €), 10 TB (45 €) oder 20 TB (89 €).",
      obCheckoutCanceled: "Checkout abgebrochen. Keine Hetzner-Box bestellt (Null Risiko).",
      obCheckoutSuccess: "Stripe-Zahlung bestätigt! Hetzner Storage Box wird bereitgestellt…",
      obPortalReturned: "Zurück aus dem Stripe Portal. Status aktualisiert.",
      obPortalSandbox: "Stripe Portal bereit (Vorschau).",
      obGraceAlertFmt: "Zahlung ausstehend — 5 Tage Frist bis {deadline}. Bitte Karte im Stripe Portal aktualisieren. Lokale Bitxu-Apps bleiben 100% online.",
      obNextChargeLbl: "Nächste Belastung (25.):",
      obNoInvoices: "Noch keine Rechnungen vorhanden.",
      obViewStripeBtn: "Bei Stripe ansehen / zahlen",
      obDownloadPdfBtn: "PDF laden",
      obInvoicesTitle: "Rechnungen (PDF-Download)",
      obRefreshBillingBtn: "Status & Rechnungen aktualisieren",
      obBillingRoleNote: "Nur externes Backup-S3 (kein Ausfall lokaler Apps). Abrechnung am 25.; 5 Tage Frist vor automatischer Hetzner-Löschung.",
      obBillingTitle: "Abo, Abrechnung am 25. & Rechnungen",
      obPortalBtn: "Karte & Tarif verwalten (Stripe Portal)",
      obLocationLbl: "EU-Standort (Hetzner):",
      obUpgradePending: "Stripe-Checkout wird erstellt…",
      obUpgradeSandbox: "Checkout bereit (Vorschau): {plan} ({price}/Monat). Aktivierung automatisch nach Zahlung.",
      obDoneDownloadBtn: "Herunterladen & selbst installieren",
      obRestartBtn: "Neu starten",
      obCheckTitle: "Erste 3 Schritte (< 5 Min.)",
      obCheck1: "Speichere den Zero-Knowledge-Schlüssel sicher außerhalb des Browsers.",
      obCheck2: "Lade dein erstes Dokument oder eine Notiz in deinen Kontextraum hoch.",
      obCheck3: "Verbinde deinen KI-Agenten per MCP oder kopple ein Bitxu im Wohnzimmer.",
      pricingEyebrow: "Transparente, lineare EU-Preise",
      pricingTitle: "1:1 Hetzner Storage Box Backup-Preise — nur 5 / 10 / 20 TB",
      pricingLead: "2 GB gratis testen. Zahle nur für genutzten Backup-S3-Speicher — keine Pakete, keine Nutzergebühren. Abrechnung am 25. mit 5 Tagen Frist.",
      pricingCta: "Plan wählen",
      pricingFreeCta: "Gratis starten",
      pricingCustomCta: "Cluster planen",
      pricingPerMo: "/Monat",
      pricingSelfhostNote: "Lieber null Monatsgebühren? Lade Bitxu (ELv2, source-available) herunter und installiere ein Bitxu im Wohnzimmer oder auf deinem VPS: 0 € Lizenz.",
      calcTitle: "Zahle nur für Backup-Speicher — 5 / 10 / 20 TB S3",
      calcSubtitle: "Keine Pakete oder Extra-Nodes. Vergleicht Sitzplatz-Abos mit Hetzner-Boxen (5, 10, 20 TB).",
      calcLabel: "Geschätzte Nutzer",
      calcGbLabel: "Geschätzter Bedarf pro Nutzer",
      calcBtTitle: "Big-Tech-Cloud",
      calcBtNote: "Fix 20 €/Nutzer/Monat (Office, Mail, Drive & Passwörter pro Sitzplatz).",
      calcBxTitle: "bitXu Backup S3 (Hetzner Storage Box)",
      calcSaveTitle: "Geschätzte Ersparnis mit bitXu Cloud",
      calcPerUserSuffix: "/Nutzer/Monat (ca.)",
      calcBtPerUserSuffix: "/Nutzer/Monat",
      calcTotalPrefix: "Gesamt:",
      calcBtTotalPrefix: "Gesamt Lizenzen:",
      calcSavedSuffix: "gespart",
      calcGbNeededLbl: "Gesamter Speicherbedarf",
      calcGbAvailLbl: "Dedizierter Speicher",
      calcGbFreeLbl: "Freier Speicher",
      calcSharedComputeLbl: "Nur Backup-S3 (0 € extra pro Nutzer)",
      calcTeamNodeLbl: "Nur Backup-S3 (0 € extra pro Nutzer)",
      calcUsablePerUserLbl: "pro Nutzer verfügbar",
      calcUsedLbl: "belegt",
      calcBoxSuffix: "Box(en)",
      calcDisclaimer: "Ehrlicher Umfang: nur externer Backup-S3-Speicher (ohne Pakete). Hetzner BX21 (5 TB 24 €), BX31 (10 TB 45 €), BX41 (20 TB 89 €). Self-Hosting ist kostenlos (ELv2).",
      packsTitle: "3 Souveränitäts-Pakete mit einem Klick",
      packsLead: "Jedes Paket prüft CPU, RAM, Speicher und Profil vor der Installation.",
      topoTitle: "Eine Steuerungsebene. Drei unabhängige Topologien.",
      topoHome: "Nur Zuhause (*.bitxu.home)",
      topoVps: "Nur eigener VPS (*.firma.de)",
      topoHybrid: "Föderierter Hybrid (Zuhause ↔ VPS / Anywhere)",
      replTitle: "Was du abschaltest vs. was du einschaltest",
      replLead: "Echte Open-Source-Engines als isolierte Bitxu-Module mit einheitlichem SSO.",
      replThArea: "Bereich",
      replThOss: "Open-Source-Engine",
      compTitle: "Big-Tech-Cloud vs. bitXu-Ökosystem",
      compThDim: "Dimension",
      compThBt: "Traditionelle Cloud (Big Tech)",
      compThBx: "bitXu-Ökosystem",
      compRows: [
        ["Dateneigentum", "Gemietet und anfällig für Preiserhöhungen", "100% deins auf eigener Hardware, VPS oder EU-Box"],
        ["Privatsphäre", "Dauerhaftes Scannen für Werbung", "Null Tracker. Internes DNS + TLS + Zero-Knowledge"],
        ["Künstliche Intelligenz", "Gefangener Speicher; Chats trainieren fremde Modelle", "0-Retention-Anbieter + eigener MCP-Speicher"],
        ["Skalierbarkeit", "Steigende Monatsabos pro Person", "2 GB Test + 1:1 Hetzner 5/10/20 TB Backup-Boxen (4,45–4,80 €/TB)"],
        ["Ausfallsicherheit", "Stillstand bei Cloud- oder Netzausfall", "Local-First-Bitxu + föderiertes Anywhere (*.is.bitxu.com)"]
      ],
      techTitle: "Unter der Haube (transparente Technik)",
      techH1: "Zielunabhängige Architektur",
      techP1: "Rust-Control-Plane (bitxu-ctl), schlankes K3s, Hardware-Check vor Updates, Single-Writer-Sync-Log, EU-Hetzner-Boxen & SigV4-S3 mit harten Quoten sowie LLDAP+OIDC / Authentik.",
      techH2: "VPS-Setup in 1 Befehl",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain firma.de --pack pack-pime",
      footer: "bitXu.com — Erstelle deinen Kontext. Kontrolliere deine Daten. Besitze deinen Wert.",
      decimalSep: ",",
      moUnit: "€/Monat",
      yrUnit: "€/Jahr",
      savedFmt: "{amount} €/Monat",
      mpEyebrow: "Hardware- & Software-Marktplatz · Coming Soon",
      mpTitle: "Modulare Lokalserver und zertifizierte Software-Karten",
      mpLead: "Laufende Dienste (wie 5/10/20 TB Hetzner S3-Backups) bleiben strikt von der Hardware getrennt. Hier kaufst du deinen Basis-Server und vorkonfigurierte Steckkarten von bitXu und Drittanbietern.",
      mpLayerServices: "Ebene 1 · Laufende Dienste: 5/10/20 TB Hetzner S3-Backups",
      mpLayerHardware: "Ebene 2 · Hardware + Software-Karten: Coming Soon",
      mpFilterAll: "Alle (8)",
      mpFilterServer: "Lokalserver",
      mpFilterStorage: "Fotos & S3",
      mpFilterMedia: "Filme & Musik",
      mpFilterBusiness: "Business & KMU",
      mpFilterAi: "Lokale KI",
      mpComingSoon: "Coming Soon",
      mpReplacesLbl: "Ersetzt:",
      mpHardwareLbl: "Hardware-Profil",
      mpMakerOfficial: "bitXu Hardware",
      mpMakerThirdParty: "Drittanbieter",
      mpCardBtn: "Coming Soon · Vorschau",
      mpPartnerBadge: "Für Softwarehersteller · Coming Soon",
      mpPartnerTitle: "Verkaufe deine Software vorintegriert in einem lokalen Bitxu-Server",
      mpPartnerDesc: "Rechnungen, Lohnabrechnung, Medien oder KI — ohne eigenes PCB-Design oder Lagerrisiko. Pakete dein Modul einfach auf ein zertifiziertes Profil.",
      mpStep1: "Veröffentliche dein bitxu-module.json für ein zertifiziertes Profil (Storage, KMU, Media oder KI/NPU).",
      mpStep2: "EU-Fertiger bauen und flashen auf Bestellung (CE-Konformität & Garantie inklusive).",
      mpStep3: "Automatische Aufteilung via Stripe Connect: Fertiger + Softwarehersteller + Bitxu-Gebühr.",
      mpPartnerNote: "Kein Lock-in: Selbst wenn ein Anbieter aufhört, bleibt die Hardware mit offenem Bitxu OS bei dir."
    },
    ca: {
      docTitle: "bitXu.com — Crea el teu context. Controla les teves dades. Posseeix el teu valor.",
      langAria: "Idioma",
      navManifesto: "Per què bitXu",
      navAudiences: "Per a qui",
      navRoadmap: "Full de ruta",
      navPricing: "Preus",
      navMarketplace: "Marketplace",
      navOnboarding: "Començar gratis",
      navOss: "Open Source",
      eyebrow: "Infraestructura de Context Sobirà · Casa, VPS o Núvol UE",
      h1: "Crea el teu context. Controla les teves dades. Sigues posseïdor del teu valor.",
      heroSub: "Aprofita els avantatges del cloud sense pagar el peatge del control. bitXu converteix les eines d'IA i núvol de les Big Tech en simples utilitats intercanviables: els teus documents, records, models de dades i context d'IA continuen sent 100% teus.",
      ctaPrimary: "Començar gratis (2 GB)",
      ctaSecondary: "Llegir el manifest",
      heroPill1: "0% rastreig · 0% perfilat",
      heroPill2: "2 GB gratis · Sense targeta",
      heroPill3: "Emmagatzematge UE · ELv2 descarregable",
      fxSovereign: "Sobirà (bitXu)",
      fxCaptive: "Captiu (Big Tech)",
      fxUnplug: "Desconnectar oligarques",
      fxSwap: "Canviar model IA",
      fxHint: "Clica qualsevol node per alternar accés",
      fxCoreTitle: "EL TEU CONTEXT",
      fxLivingRoom: "Saló",
      fxOrbitTags: ["Docs", "Dades", "Memòria", "Vault"],
      fxPersonTitle: "TU",
      fxPersonSubCaptive: "5 contexts separats",
      fxSiloPrefix: "Context",
      fxStatusSov: "100% Teu · {n} eina/es connectada/es",
      fxStatusSovZero: "100% Teu · Aïllat",
      fxStatusCap: "5 contexts separats sobre tu",
      manEyebrow: "La plataforma que no volen que tinguis",
      manTitle: "Recupera la propietat davant dels tecnoligarques.",
      manLead: "Avui, Zuckerberg, Page, Musk, Altman i Amodei t'ofereixen eines còmodes amb un peatge ocult: capturen el teu context, venen les teves dades, entrenen els seus models amb la teva vida i controlen el teu valor. bitXu gira la truita. El teu context viu al teu Nucli Sobirà: les seves plataformes són només eines intercanviables.",
      manPillNote: "→ Només eines intercanviables",
      manC1H: "Per a què serveix bitXu",
      manC1P: "Un Espai de Context Sobirà sempre disponible on viuen els teus arxius, correu, contrasenyes, models de dades i memòria d'agents d'IA, sense cedir mai la propietat.",
      manC2H: "Avantatges del cloud, zero peatge",
      manC2P: "Disponibilitat 24/7, sincronització mòbil, emmagatzematge xifrat a la UE i apps en un clic, sense impost per usuari ni pujades silencioses de preu.",
      manC3H: "Mana tu sobre les teves dades",
      manC3P: "Comença gratis amb 2 GB, amplia amb caixes dedicades Hetzner UE o descarrega el codi ELv2 per instal·lar-te un Bitxu al saló o en un VPS propi.",
      whyEyebrow: "Per què és gratuït · Per què és diferent",
      whyTitle: "Gratuït perquè el provis — fet perquè el núvol sigui secundari",
      whyLead: "A diferència d'altres clouds que t'atrauen per tancar les teves dades, bitXu et dona un backup S3 senzill si busques comoditat, et deixa instal·lar-ho al teu servidor si en saps prou, conserva el context quan canvies de LLM o de harness, i amb un servidor local Plug & Play sobrevius a qualsevol desconnexió.",
      audEyebrow: "Pensat per a cada escala",
      audTitle: "Una base sobirana per a particulars, professionals i negocis",
      audLead: "Tant si protegeixes records familiars, coneixement professional o tota una empresa, la infraestructura és teva i deixes de pagar lloguer pel teu propi valor.",
      roadEyebrow: "El que estem preparant",
      roadTitle: "El teu negoci en un servidor low-cost i protecció contra apagades",
      roadLead: "La sobirania va més enllà de la privacitat: vol dir continuar funcionant encara que apugin preus, tanquin comptes o caigui la xarxa.",
      obEyebrow: "Registre i Onboarding · 4 passos clars",
      obTitle: "En quin món entres quan et registres a bitXu.com",
      obLead: "La sobirania no és lletra petita al peu de pàgina: abans de crear el teu espai queda clar què és teu, què és gratuït i com te'l pots emportar quan vulguis.",
      obSteps: ["El Pacte", "Espai i Camí", "Què actives", "Espai llest"],
      obS1Title: "1. Les 3 regles de Bitxu: Sobirania del Context",
      obS1Sub: "Els models d'IA canviaran cada pocs mesos, però el teu context —documents, models de dades i memòria d'agents— continua sent teu per sempre.",
      obP1Tag: "Propietat real",
      obP1H: "Sobirania del Context",
      obP1P: "Un espai sempre disponible a la xarxa on viuen els teus documents, els teus models de dades i la memòria dels teus agents. Zero rastreig i zero entrenament de models aliens.",
      obP2Tag: "Autoallotjable",
      obP2H: "Codi descarregable (ELv2)",
      obP2P: "Si demà vols instal·lar un Bitxu al saló o en un VPS propi, te'l descarregues i el corres gratis sense dependre de nosaltres.",
      obP3Tag: "Honest des del dia 1",
      obP3H: "Capa gratuïta de 2 GB sense targeta",
      obP3P: "Comences avui al nostre servidor europeu amb 2 GB gratuïts. Quan vulguis més espai, esculls una caixa dedicada Hetzner (1, 5, 10 o 20 TB) activada un cop pagada — o connectes un Bitxu al saló i continues gratis.",
      obEmailLbl: "El teu correu",
      obEmailPlaceholder: "tu@domini.cat",
      obSlugLbl: "Nom del teu espai de context",
      obSlugPlaceholder: "la-meva-casa",
      obSlugPreviewPrefix: "El teu espai viurà a:",
      obLicenseNote: "Transparència de llicència: el nucli de Bitxu es publica sota Elastic License 2.0 (ELv2, source-available). Pots descarregar-lo, modificar-lo i autoallotjar-lo gratis per a ús personal o intern d'empresa; només es restringeix revendre'l com a SaaS gestionat a tercers.",
      obErrEmail: "Introdueix un correu electrònic vàlid per continuar.",
      obErrSlug: "Tria un nom d'espai de 3 a 32 caràcters (lletres, números o guions).",
      obNext: "Següent pas →",
      obBack: "← Enrere",
      obFinish: "Crear el meu Espai Sobirà →",
      obCreating: "Aprovisionant espai…",
      obS2Title: "2. El teu espai i els camins de creixement",
      obS2Sub: "Tria començar gratis amb 2 GB, contractar una caixa dedicada Hetzner UE (1, 5, 10 o 20 TB amb trànsit il·limitat) o autoallotjar quan t'instal·lis un Bitxu al saló / VPS.",
      obQuotaHead: "Capa gratuïta inclosa: 2 GB de context sempre connectat",
      obQuotaBadge: "0 €/mes · Sense targeta",
      obQuotaMeta: "El nostre servidor gestiona el còmput, la BD i la memòria MCP. Els plans de pagament creen automàticament la teva pròpia caixa dedicada a Hetzner (Alemanya/Finlàndia, 100% UE) només després de confirmar el pagament.",
      obPathFreeChip: "Recomanat per començar",
      obPathFreeH: "Capa Gratuïta · Context",
      obPathFreePrice: "0 €/mes",
      obPathFreeP: "2 GB sempre connectats i 10 GB/mes de trànsit. Ideal per provar Bitxu o fer de pont gratuït quan t'instal·les un Bitxu al saló.",
      obPathCloudChip: "Hetzner Storage Box · Només backup",
      obPathCloudH: "Backup S3 extern (5 / 10 / 20 TB)",
      obPathCloudPrice: "Des de 24 €/mes (5 TB)",
      obPathCloudP: "Revenda 1:1 d'Hetzner BX21/BX31/BX41 amb capa S3. Només backups externs: les teves apps segueixen operatives si cancel·les. Cobrament dia 25 (5 dies de gràcia).",
      obPathSelfChip: "0 € llicència",
      obPathSelfH: "Autoallotjament (Casa / VPS)",
      obPathSelfPrice: "0 € / el teu disc",
      obPathSelfP: "Descarrega Bitxu per instal·lar-te un Bitxu al saló o en un VPS propi. Capacitat il·limitada al teu disc i federable amb la capa gratuïta.",
      obPlanSelectLbl: "Tria la capacitat de backup Hetzner Storage Box (5 / 10 / 20 TB, alta auto després del pagament Stripe):",
      obS3EuNote: "Només backup S3 · fsn1 (DE) o hel1 (FI) · Trànsit il·limitat · 100 subcomptes · RAID + checksums (host únic UE) · Cobrament dia 25 amb 5 dies de gràcia.",
      obSelfhostH: "Desplegament sobirà en 1 comanda",
      obSelfhostP: "Corre el mateix pla de control quan t'instal·lis un Bitxu al saló o en un VPS propi. Després pots federar-lo amb el teu espai gratuït de 2 GB.",
      obGithubBtn: "Descarregar codi a GitHub (bitxu-com)",
      obS3Title: "3. Què apagues i què actives avui?",
      obS3Sub: "Marca els serveis Big Tech que vols substituir. Et recomanem el Pack Bitxu adequat i et mostrem els 4 Modes de Residència.",
      obRecPackLbl: "Pack Bitxu recomanat",
      obRecSpaceLbl: "Espai orientatiu",
      obRecSaveLbl: "Estalvi estimat vs Big Tech",
      obResTitle: "Tu decideixes on viu cada dada (Modes de Residència)",
      obResSub: "Pots canviar el mode de residència de cada aplicació en qualsevol moment sense perdre les teves dades.",
      obS4Badge: "Espai preparat",
      obModeLive: "Aprovisionat via API (Pay-First · Hetzner UE)",
      obModePreview: "Vista prèvia local (API no accessible des d'aquest navegador)",
      obS4Title: "4. El teu Espai de Context Sobirà està llest",
      obS4Sub: "Guarda la teva clau de recuperació Zero-Knowledge abans de continuar: només es genera al teu navegador i mai surt del teu dispositiu.",
      obSumSpaceLbl: "El teu espai i quota",
      obSumQuotaFmt: "{used} / {total} GB · Egress inclòs: {egress} GB/mes",
      obSumQuotaUnlimitedFmt: "{used} / {total} · Trànsit il·limitat (Hetzner UE)",
      obZkLbl: "Clau Zero-Knowledge (local)",
      obZkChip: "Mai surt del navegador",
      obZkWarn: "Generada amb CSPRNG al teu dispositiu. Bitxu no pot llegir els teus backups ni recuperar aquesta clau si la perds.",
      obZkCopy: "Copiar clau",
      obZkCopied: "Clau copiada ✓",
      obZkDownload: "Descarregar .txt",
      obUpgradeBtn: "Subscriure / Canviar backup (Stripe)",
      obUpgradeFreeNote: "Estàs a la prova gratuïta (2 GB local). Afegeix backup S3 Hetzner quan vulguis: 5 TB (24 €), 10 TB (45 €) o 20 TB (89 €).",
      obCheckoutCanceled: "Checkout cancel·lat. No s'ha contractat cap caixa Hetzner (risc zero).",
      obCheckoutSuccess: "Pagament Stripe confirmat! Aprovisionant la teva Hetzner Storage Box de backup…",
      obPortalReturned: "Has tornat del Portal Stripe. Estat actualitzat.",
      obPortalSandbox: "Portal Stripe preparat (vista prèvia): gestiona targeta, NIF i baixa quan es connecti Stripe real.",
      obGraceAlertFmt: "Pagament pendent — període de gràcia de 5 dies fins {deadline}. Actualitza la targeta al Portal Stripe. Les teves apps locals segueixen 100% operatives.",
      obNextChargeLbl: "Propera càrrega (dia 25):",
      obNoInvoices: "Encara no hi ha factures. Es generen automàticament en pagar per Stripe.",
      obViewStripeBtn: "Veure / Pagar a Stripe",
      obDownloadPdfBtn: "Descarregar PDF",
      obInvoicesTitle: "Factures (descàrrega PDF)",
      obRefreshBillingBtn: "Actualitzar estat i factures",
      obBillingRoleNote: "Només backup S3 extern (zero caiguda de les teves apps locals si no pagues o cancel·les). Cobrament dia 25; 5 dies de gràcia abans de baixa auto a Hetzner.",
      obBillingTitle: "Subscripció, cobrament dia 25 i factures",
      obPortalBtn: "Gestionar targeta i pla (Portal Stripe)",
      obLocationLbl: "Ubicació UE (Hetzner):",
      obUpgradePending: "Creant sessió de Stripe Checkout…",
      obUpgradeSandbox: "Sessió de pagament preparada (mode vista prèvia): pla {plan} ({price}/mes). La caixa s'activa automàticament un cop cobrada.",
      obDoneDownloadBtn: "Descarregar i instal·lar al meu servidor",
      obRestartBtn: "Tornar a començar",
      obCheckTitle: "Primers 3 passos (< 5 min)",
      obCheck1: "Desa la clau Zero-Knowledge en un lloc segur fora del navegador.",
      obCheck2: "Puja el primer document o nota al teu Espai de Context Sobirà.",
      obCheck3: "Connecta el teu Agent Sobirà via MCP o federa un Bitxu al saló.",
      pricingEyebrow: "Preus UE transparents i lineals",
      pricingTitle: "Preu 1:1 Hetzner Storage Box backup — només 5 / 10 / 20 TB",
      pricingLead: "Prova Bitxu gratis (2 GB). Paga només per l'emmagatzematge S3 de backup que facis servir — sense paquets ni llicències per usuari. Cobrament dia 25 amb 5 dies de gràcia.",
      pricingCta: "Triar aquest pla",
      pricingFreeCta: "Començar gratis",
      pricingCustomCta: "Planificar clúster",
      pricingPerMo: "/mes",
      pricingSelfhostNote: "Prefereixes zero quotes mensuals? Descarrega Bitxu (ELv2, source-available) i instal·la't un Bitxu al saló o en un VPS propi: 0 € de llicència i federable amb la teva capa gratuïta de 2 GB.",
      calcTitle: "Paga només pel backup — 5 / 10 / 20 TB S3",
      calcSubtitle: "Sense paquets ni nodes extra. Compara quotes per usuari amb caixes Hetzner Storage Box (5, 10, 20 TB o caixes de 20 TB apilades).",
      calcLabel: "Usuaris estimats",
      calcGbLabel: "Consum estimat per usuari",
      calcBtTitle: "Núvol Big Tech",
      calcBtNote: "20 €/usuari/mes fix (oficina, correu, disc i contrasenyes; pagues per cada persona).",
      calcBxTitle: "bitXu Backup S3 (Hetzner Storage Box)",
      calcSaveTitle: "Estalvi Estimat amb bitXu Cloud",
      calcPerUserSuffix: "/usuari/mes (estimat)",
      calcBtPerUserSuffix: "/usuari/mes",
      calcTotalPrefix: "Total:",
      calcBtTotalPrefix: "Total llicències:",
      calcSavedSuffix: "estalviats",
      calcGbNeededLbl: "Consum total estimat",
      calcGbAvailLbl: "Espai dedicat contractat",
      calcGbFreeLbl: "Espai lliure restant",
      calcSharedComputeLbl: "Només backup S3 (0 € extra per usuari)",
      calcTeamNodeLbl: "Només backup S3 (0 € extra per usuari)",
      calcUsablePerUserLbl: "disponibles per usuari",
      calcUsedLbl: "ocupat",
      calcBoxSuffix: "caixa/es",
      calcDisclaimer: "Càlcul realista: només capacitat S3 de backup extern (sense paquets). Hetzner BX21 (5 TB 24 €), BX31 (10 TB 45 €), BX41 (20 TB 89 €). El programari Bitxu autoallotjat és gratuït (ELv2).",
      packsTitle: "3 Packs de Sobirania instal·lables en un clic",
      packsLead: "Cada Pack valida automàticament la CPU, RAM, disc i perfil abans de desplegar.",
      topoTitle: "Un sol pla de control. Tres entorns independents.",
      topoHome: "Només Casa (*.bitxu.home)",
      topoVps: "Només VPS Propi (*.empresa.cat)",
      topoHybrid: "Híbrid Federat (Casa ↔ VPS / Anywhere)",
      replTitle: "Què apagues i què encens amb bitXu",
      replLead: "Motors Open Source reals empaquetats com a Mòduls Bitxu amb SSO unificat i namespaces aïllats.",
      replThArea: "Àmbit",
      replThOss: "Motor Open Source",
      compTitle: "Núvol Big Tech vs. Ecosistema bitXu",
      compThDim: "Dimensió",
      compThBt: "Núvol Tradicional (Big Tech)",
      compThBx: "Ecosistema bitXu",
      compRows: [
        ["Propietat de les dades", "Llogades i subjectes a canvis de preu", "100% teves al teu hardware, VPS o caixa UE xifrada"],
        ["Privacitat", "Escaneig per perfilat i publicitat", "Zero espies. DNS intern + TLS + xifratge Zero-Knowledge"],
        ["Intel·ligència Artificial", "Memòria captiva; els xats entrenen models", "Proveïdors 0-retention + memòria pròpia MCP"],
        ["Escalabilitat", "Plans mensuals cada cop més cars per usuari", "Prova 2 GB + caixes 1:1 Hetzner 5/10/20 TB (4,45–4,80 €/TB)"],
        ["Resiliència a apagades", "Tot cau si falla el núvol o la fibra", "Bitxu local-first + Anywhere federat (*.is.bitxu.com)"]
      ],
      techTitle: "Sota el capó (enginyeria transparent)",
      techH1: "Arquitectura Agnòstica de Destí",
      techP1: "Pla de control en Rust (bitxu-ctl), orquestració lleugera K3s, Control de Requisits abans de cada actualització, Sync Log Single-Writer per master_instance_id, caixes Hetzner UE i S3 SigV4 amb quotes estrictes i perfils LLDAP+OIDC / Authentik.",
      techH2: "Desplegament VPS en 1 comanda",
      techCmd: "./os/bitxu-vps/install-vps.sh --domain empresa.cat --pack pack-pime",
      footer: "bitXu.com — Crea el teu context. Controla les teves dades. Posseeix el teu valor.",
      decimalSep: ",",
      moUnit: "€/mes",
      yrUnit: "€/any",
      savedFmt: "{amount} €/mes",
      mpEyebrow: "Marketplace de Maquinari i Software · Coming Soon",
      mpTitle: "Servidors locals modulars i targetes de software certificades",
      mpLead: "Els serveis recurrents (com els backups S3 Hetzner de 5/10/20 TB) van separats del maquinari. Aquí podràs comprar el teu servidor local base i targetes preconfigurades de bitXu i fabricants de tercers: endollar, engegar i desconnectar-te.",
      mpLayerServices: "Capa 1 · Serveis recurrents: Backups S3 Hetzner 5/10/20 TB",
      mpLayerHardware: "Capa 2 · Targetes Maquinari + Software: Coming Soon",
      mpFilterAll: "Tot (8)",
      mpFilterServer: "Servidor local",
      mpFilterStorage: "Fotos i S3",
      mpFilterMedia: "Pel·lícules i música",
      mpFilterBusiness: "Empresa i Pime",
      mpFilterAi: "IA local",
      mpComingSoon: "Coming Soon",
      mpReplacesLbl: "Substitueix:",
      mpHardwareLbl: "Perfil de maquinari",
      mpMakerOfficial: "Maquinari bitXu",
      mpMakerThirdParty: "Fabricant tercer",
      mpCardBtn: "Coming Soon · Vista prèvia",
      mpPartnerBadge: "Per a fabricants de software · Coming Soon",
      mpPartnerTitle: "Ven el teu software preintegrat dins d'un servidor local Bitxu",
      mpPartnerDesc: "Facturació, nòmines, clíniques, multimèdia o IA — sense dissenyar plaques ni tenir estoc. Empaqueta el teu mòdul sobre un perfil certificat i que el client només l'hagi d'endollar.",
      mpStep1: "Publica el teu bitxu-module.json indicant el perfil certificat (Storage, Pime, Media o IA/NPU).",
      mpStep2: "Ensambladors UE fabriquen i graven sota comanda (marcatge CE i garantia física inclosos).",
      mpStep3: "Repartiment automàtic via Stripe Connect: ensamblador + fabricant de software + comissió Bitxu.",
      mpPartnerNote: "Zero lock-in: encara que un fabricant tanqui, el client conserva el maquinari físic corrent Bitxu OS obert."
    }
  };

  const STORAGE_KEY = "bitxu_lang";
  const SUPPORTED_LANGS = LANG_OPTIONS.map((o) => o.code);

  function normalizeLang(raw) {
    if (typeof raw !== "string") return null;
    const base = raw.trim().toLowerCase().split(/[-_]/)[0];
    return SUPPORTED_LANGS.includes(base) ? base : null;
  }

  function readStoredLang() {
    try {
      return normalizeLang(window.localStorage.getItem(STORAGE_KEY));
    } catch (_err) {
      return null;
    }
  }

  function saveLang(code) {
    try {
      window.localStorage.setItem(STORAGE_KEY, code);
    } catch (_err) {
      // Ignore private browsing storage restrictions
    }
  }

  function detectBrowserLang() {
    const candidates = [];
    if (typeof navigator !== "undefined") {
      if (Array.isArray(navigator.languages)) candidates.push(...navigator.languages);
      if (navigator.language) candidates.push(navigator.language);
      if (navigator.userLanguage) candidates.push(navigator.userLanguage);
    }
    for (const candidate of candidates) {
      const normalized = normalizeLang(candidate);
      if (normalized) return normalized;
    }
    return "en";
  }

  // Exact resolution: 1) saved choice, 2) browser language, 3) English
  function resolveInitialLang() {
    const stored = readStoredLang();
    if (stored) return stored;
    return detectBrowserLang();
  }

  let lang = resolveInitialLang();
  let topo = "home";
  let mpFilter = "all";
  let fxState = { mode: "sovereign", connectedCount: 1, activeTool: "OpenAI · Altman" };

  const ob = {
    step: 1,
    email: "",
    slug: "",
    path: "free",
    selectedPlanId: "tier-5tb",
    selectedLocation: "fsn1",
    billingSub: null,
    invoices: [],
    selectedGoals: ["context_agents", "vault"],
    recoveryKey: "",
    provisioned: null,
    copied: false,
    busy: false,
    upgradeMsg: ""
  };

  function setText(id, val) {
    const el = document.getElementById(id);
    if (el) el.textContent = val;
  }

  function slugify(raw) {
    return String(raw || "")
      .trim()
      .toLowerCase()
      .replace(/[^a-z0-9-]+/g, "-")
      .replace(/-+/g, "-")
      .replace(/^-|-$/g, "")
      .slice(0, 32);
  }

  function generateRecoveryKey() {
    const bytes = new Uint8Array(24);
    if (window.crypto && window.crypto.getRandomValues) {
      window.crypto.getRandomValues(bytes);
    } else {
      for (let i = 0; i < bytes.length; i++) bytes[i] = Math.floor(Math.random() * 256);
    }
    const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("").toUpperCase();
    return "BXK-" + hex.match(/.{1,4}/g).join("-");
  }

  function getPlanById(id) {
    return window.BITXU_CATALOG.plans.find((p) => p.id === id) || window.BITXU_CATALOG.plans[0];
  }

  function getEffectiveOnboardingPlan() {
    if (ob.path === "cloud") return getPlanById(ob.selectedPlanId);
    return getPlanById("tier-free");
  }

  function fmtPlanPrice(price, sep) {
    if (price === null || price === undefined) return "—";
    return Number.isInteger(price) ? price + " €" : price.toFixed(2).replace(".", sep) + " €";
  }

  function fmtCapLabel(gb) {
    return gb >= 1000 ? Math.round(gb / 1000) + " TB" : gb + " GB";
  }

  function renderLangMenu() {
    const current = LANG_OPTIONS.find((o) => o.code === lang) || LANG_OPTIONS[0];
    setText("lang-current-label", current.short + " · " + current.native);
    const trigger = document.getElementById("lang-trigger");
    if (trigger) trigger.setAttribute("aria-label", I18N[lang].langAria);
    const pop = document.getElementById("lang-popover");
    if (!pop) return;
    pop.innerHTML = LANG_OPTIONS.map(
      (o) =>
        '<button type="button" class="lang-opt' + (o.code === lang ? " active" : "") + '" role="option" aria-selected="' +
        (o.code === lang ? "true" : "false") + '" data-lang="' + o.code + '">' +
        "<span>" + o.native + "</span>" +
        '<span class="lang-opt-code">' + o.code + "</span></button>"
    ).join("");
    pop.querySelectorAll("button[data-lang]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const next = normalizeLang(btn.dataset.lang);
        if (!next) return;
        lang = next;
        saveLang(lang);
        pop.hidden = true;
        if (trigger) trigger.setAttribute("aria-expanded", "false");
        render();
      });
    });
  }

  function updateFxTelemetry() {
    const t = I18N[lang];
    const tel = document.getElementById("fx-telemetry");
    if (!tel) return;
    if (fxState.mode === "captive") {
      tel.textContent = t.fxStatusCap;
      tel.classList.add("captive");
    } else if (fxState.connectedCount === 0) {
      tel.textContent = t.fxStatusSovZero;
      tel.classList.remove("captive");
    } else {
      tel.textContent = t.fxStatusSov.replace("{n}", String(fxState.connectedCount));
      tel.classList.remove("captive");
    }
    const bSov = document.getElementById("btn-fx-sovereign");
    const bCap = document.getElementById("btn-fx-captive");
    if (bSov) bSov.classList.toggle("active", fxState.mode === "sovereign");
    if (bCap) bCap.classList.toggle("active", fxState.mode === "captive");
  }

  function renderWhyDifferent() {
    const grid = document.getElementById("why-grid");
    if (!grid || !window.BITXU_CATALOG.pillars) return;
    grid.innerHTML = window.BITXU_CATALOG.pillars
      .map(
        (p) =>
          '<article class="why-card' + (p.key ? " featured" : "") + '">' +
          '<span class="chip' + (p.key ? " ok" : "") + '" style="align-self:flex-start;">' + p.badge[lang] + "</span>" +
          "<h3>" + p.title[lang] + "</h3>" +
          "<p>" + p.desc[lang] + "</p>" +
          "</article>"
      )
      .join("");
  }

  function renderAudiences() {
    const grid = document.getElementById("audience-grid");
    if (!grid) return;
    grid.innerHTML = window.BITXU_CATALOG.audiences
      .map(
        (a, idx) =>
          '<article class="aud-card' + (idx === 2 ? " featured" : "") + '">' +
          '<span class="chip ok" style="align-self:flex-start;">' + a.tag[lang] + "</span>" +
          "<h3>" + a.title[lang] + "</h3>" +
          "<p>" + a.lead[lang] + "</p>" +
          '<ul class="aud-bullets">' + a.bullets[lang].map((b) => "<li>" + b + "</li>").join("") + "</ul>" +
          '<div class="aud-anchor">' + a.anchor[lang] + "</div>" +
          '<button type="button" class="btn ' + (idx === 2 ? "btn-primary" : "btn-secondary") +
          '" data-aud-plan="' + a.targetPlan + '" data-aud-path="' + a.targetPath + '">' + a.cta[lang] + "</button>" +
          "</article>"
      )
      .join("");
    grid.querySelectorAll("button[data-aud-plan]").forEach((btn) => {
      btn.addEventListener("click", () => {
        ob.path = btn.dataset.audPath;
        if (ob.path === "cloud") ob.selectedPlanId = btn.dataset.audPlan;
        ob.step = ob.email && slugify(ob.slug).length >= 3 ? 2 : 1;
        renderOnboarding();
        const section = document.getElementById("onboarding");
        if (section && section.scrollIntoView) section.scrollIntoView({ behavior: "smooth" });
      });
    });
  }

  function renderRoadmap() {
    const grid = document.getElementById("roadmap-grid");
    if (!grid) return;
    grid.innerHTML = window.BITXU_CATALOG.roadmap
      .map(
        (r) =>
          '<article class="road-card">' +
          '<span class="chip ok" style="align-self:flex-start;">' + r.status[lang] + "</span>" +
          "<h3>" + r.title[lang] + "</h3>" +
          "<p>" + r.desc[lang] + "</p>" +
          "</article>"
      )
      .join("");
  }

  function renderOnboarding() {
    const t = I18N[lang];
    const cat = window.BITXU_CATALOG;
    const links = cat.onboarding.links;

    setText("t-ob-eyebrow", t.obEyebrow);
    setText("t-ob-title", t.obTitle);
    setText("t-ob-lead", t.obLead);

    const stepper = document.getElementById("ob-stepper");
    if (stepper) {
      stepper.innerHTML = t.obSteps
        .map((label, idx) => {
          const stepNum = idx + 1;
          const active = ob.step === stepNum;
          const done = ob.step > stepNum;
          return (
            '<button type="button" class="ob-step-btn' +
            (active ? " active" : "") +
            (done ? " done" : "") +
            '" data-ob-step="' + stepNum + '">' +
            '<span class="ob-step-num">' + (done ? "✓" : stepNum) + "</span>" +
            "<span>" + label + "</span>" +
            "</button>"
          );
        })
        .join("");
      stepper.querySelectorAll("button[data-ob-step]").forEach((btn) => {
        btn.addEventListener("click", () => {
          const target = Number(btn.dataset.obStep);
          if (target < ob.step || (target <= 3 && ob.step >= 2)) {
            ob.step = target;
            renderOnboarding();
          }
        });
      });
    }

    for (let s = 1; s <= 4; s++) {
      const panel = document.getElementById("ob-step-" + s);
      if (panel) panel.hidden = ob.step !== s;
    }

    // Step 1
    setText("t-ob-s1-title", t.obS1Title);
    setText("t-ob-s1-sub", t.obS1Sub);
    setText("t-ob-p1-tag", t.obP1Tag);
    setText("t-ob-p1-h", t.obP1H);
    setText("t-ob-p1-p", t.obP1P);
    setText("t-ob-p2-tag", t.obP2Tag);
    setText("t-ob-p2-h", t.obP2H);
    setText("t-ob-p2-p", t.obP2P);
    setText("t-ob-p3-tag", t.obP3Tag);
    setText("t-ob-p3-h", t.obP3H);
    setText("t-ob-p3-p", t.obP3P);
    setText("t-ob-email-lbl", t.obEmailLbl);
    setText("t-ob-slug-lbl", t.obSlugLbl);
    setText("t-ob-license-note", t.obLicenseNote);
    setText("btn-ob-next-1", t.obNext);

    const emailEl = document.getElementById("ob-email");
    if (emailEl) {
      emailEl.placeholder = t.obEmailPlaceholder;
      if (emailEl.value !== ob.email) emailEl.value = ob.email;
    }
    const slugEl = document.getElementById("ob-slug");
    if (slugEl) {
      slugEl.placeholder = t.obSlugPlaceholder;
      if (slugEl.value !== ob.slug) slugEl.value = ob.slug;
    }
    const previewSlug = slugify(ob.slug) || t.obSlugPlaceholder;
    setText("ob-slug-preview", t.obSlugPreviewPrefix + " " + previewSlug + ".is.bitxu.com");

    // Step 2
    setText("t-ob-s2-title", t.obS2Title);
    setText("t-ob-s2-sub", t.obS2Sub);
    setText("t-ob-quota-head", t.obQuotaHead);
    setText("t-ob-quota-badge", t.obQuotaBadge);
    setText("t-ob-quota-meta", t.obQuotaMeta);
    setText("t-ob-path-free-chip", t.obPathFreeChip);
    setText("t-ob-path-free-h", t.obPathFreeH);
    setText("t-ob-path-free-price", t.obPathFreePrice);
    setText("t-ob-path-free-p", t.obPathFreeP);
    setText("t-ob-path-cloud-chip", t.obPathCloudChip);
    setText("t-ob-path-cloud-h", t.obPathCloudH);
    setText("t-ob-path-cloud-price", t.obPathCloudPrice);
    setText("t-ob-path-cloud-p", t.obPathCloudP);
    setText("t-ob-path-self-chip", t.obPathSelfChip);
    setText("t-ob-path-self-h", t.obPathSelfH);
    setText("t-ob-path-self-price", t.obPathSelfPrice);
    setText("t-ob-path-self-p", t.obPathSelfP);
    setText("t-ob-plan-select-lbl", t.obPlanSelectLbl);
    setText("t-ob-location-lbl", t.obLocationLbl);
    setText("t-ob-s3-eu-note", t.obS3EuNote);
    document.querySelectorAll("#ob-loc-pills button[data-loc]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.loc === ob.selectedLocation);
    });
    setText("t-ob-selfhost-h", t.obSelfhostH);
    setText("t-ob-selfhost-p", t.obSelfhostP);
    setText("btn-ob-back-2", t.obBack);
    setText("btn-ob-next-2", t.obNext);

    const ghLink = document.getElementById("ob-github-link");
    if (ghLink) {
      ghLink.href = links.githubUrl;
      ghLink.textContent = t.obGithubBtn;
    }

    ["free", "cloud", "selfhost"].forEach((k) => {
      const card = document.getElementById("ob-path-" + k);
      if (card) card.classList.toggle("selected", ob.path === k);
    });
    const cloudSel = document.getElementById("ob-cloud-selector");
    if (cloudSel) cloudSel.hidden = ob.path !== "cloud";
    const selfBox = document.getElementById("ob-selfhost-box");
    if (selfBox) selfBox.hidden = ob.path !== "selfhost";

    const pills = document.getElementById("ob-plan-pills");
    if (pills) {
      pills.innerHTML = cat.plans
        .filter((p) => p.priceEur !== null && p.priceEur > 0)
        .map(
          (p) =>
            '<button type="button" class="plan-pill' +
            (ob.selectedPlanId === p.id ? " active" : "") +
            '" data-plan-id="' + p.id + '">' +
            fmtCapLabel(p.quotaGb) +
            " · " + fmtPlanPrice(p.priceEur, t.decimalSep || ",") + t.pricingPerMo +
            "</button>"
        )
        .join("");
      pills.querySelectorAll("button[data-plan-id]").forEach((btn) => {
        btn.addEventListener("click", () => {
          ob.selectedPlanId = btn.dataset.planId;
          renderOnboarding();
        });
      });
    }

    // Step 3
    setText("t-ob-s3-title", t.obS3Title);
    setText("t-ob-s3-sub", t.obS3Sub);
    setText("t-ob-rec-pack-lbl", t.obRecPackLbl);
    setText("t-ob-rec-space-lbl", t.obRecSpaceLbl);
    setText("t-ob-rec-save-lbl", t.obRecSaveLbl);
    setText("t-ob-res-title", t.obResTitle);
    setText("t-ob-res-sub", t.obResSub);
    setText("btn-ob-back-3", t.obBack);
    setText("btn-ob-finish", ob.busy ? t.obCreating : t.obFinish);

    const goalsGrid = document.getElementById("ob-goals-grid");
    if (goalsGrid) {
      goalsGrid.innerHTML = cat.onboarding.goals
        .map((g) => {
          const checked = ob.selectedGoals.includes(g.id);
          return (
            '<label class="goal-card' + (checked ? " checked" : "") + '">' +
            '<input type="checkbox" data-goal-id="' + g.id + '"' + (checked ? " checked" : "") + " />" +
            "<span>" +
            "<strong>" + g.label[lang] + "</strong>" +
            '<span class="goal-desc">' + g.desc[lang] + "</span>" +
            '<span class="goal-meta">→ ' + g.bigtechName + " (~" + g.estGb + " GB)</span>" +
            "</span></label>"
          );
        })
        .join("");
      goalsGrid.querySelectorAll("input[data-goal-id]").forEach((cb) => {
        cb.addEventListener("change", () => {
          const gid = cb.dataset.goalId;
          if (cb.checked && !ob.selectedGoals.includes(gid)) ob.selectedGoals.push(gid);
          if (!cb.checked) ob.selectedGoals = ob.selectedGoals.filter((x) => x !== gid);
          renderOnboarding();
        });
      });
    }

    const activeGoals = cat.onboarding.goals.filter((g) => ob.selectedGoals.includes(g.id));
    const totalGb = activeGoals.reduce((acc, g) => acc + g.estGb, 0);
    const totalSaved = activeGoals.reduce((acc, g) => acc + g.bigtechSavedEur, 0);
    let recPackId = "pack-arquitectura";
    if (activeGoals.some((g) => g.recommendedPack === "pack-pime")) recPackId = "pack-pime";
    else if (activeGoals.some((g) => g.recommendedPack === "pack-llar")) recPackId = "pack-llar";
    const recPack = cat.packs.find((p) => p.id === recPackId) || cat.packs[0];
    setText("ob-rec-pack", recPack.name[lang]);
    setText("ob-rec-space", (Math.round(totalGb * 10) / 10) + " GB");
    setText("ob-rec-save", t.savedFmt.replace("{amount}", String(totalSaved)));

    const resGrid = document.getElementById("ob-res-grid");
    if (resGrid) {
      resGrid.innerHTML = cat.onboarding.residencyModes
        .map(
          (m) =>
            '<div class="res-card">' +
            "<strong>" + m.icon + " " + m.title[lang] + "</strong>" +
            "<span>" + m.desc[lang] + "</span>" +
            "</div>"
        )
        .join("");
    }

    // Step 4
    const prov = ob.provisioned;
    const effPlan = prov ? getPlanById(prov.planId) : getEffectiveOnboardingPlan();
    const spaceSlug = slugify(ob.slug) || "bitxu-space";
    setText("ob-done-badge", t.obS4Badge);
    setText("ob-done-mode-badge", prov && prov.mode === "live" ? t.obModeLive : t.obModePreview);
    setText("t-ob-s4-title", t.obS4Title);
    setText("t-ob-s4-sub", t.obS4Sub);
    setText("t-ob-sum-space-lbl", t.obSumSpaceLbl);
    setText("ob-sum-endpoint", spaceSlug + ".is.bitxu.com");
    setText(
      "ob-sum-plan",
      effPlan.name[lang] + " · " +
        (effPlan.priceEur === null
          ? effPlan.customPriceLabel[lang]
          : fmtPlanPrice(effPlan.priceEur, t.decimalSep || ",") + t.pricingPerMo)
    );
    setText(
      "ob-sum-quota",
      effPlan.unlimitedEgress
        ? t.obSumQuotaUnlimitedFmt.replace("{used}", "0").replace("{total}", fmtCapLabel(effPlan.quotaGb))
        : t.obSumQuotaFmt
            .replace("{used}", "0")
            .replace("{total}", String(effPlan.quotaGb))
            .replace("{egress}", String(effPlan.egressGb))
    );
    setText("t-ob-zk-lbl", t.obZkLbl);
    setText("t-ob-zk-chip", t.obZkChip);
    setText("ob-zk-key", ob.recoveryKey || "—");
    setText("t-ob-zk-warn", t.obZkWarn);
    setText("btn-zk-copy", ob.copied ? t.obZkCopied : t.obZkCopy);
    setText("btn-zk-download", t.obZkDownload);
    setText("btn-ob-upgrade", t.obUpgradeBtn);
    setText("btn-ob-portal", t.obPortalBtn);
    setText("btn-ob-restart", t.obRestartBtn);
    renderBillingPanel();
    setText("t-ob-check-title", t.obCheckTitle);
    setText("t-ob-check-1", t.obCheck1);
    setText("t-ob-check-2", t.obCheck2);
    setText("t-ob-check-3", t.obCheck3);

    const dlBtn = document.getElementById("ob-done-download");
    if (dlBtn) {
      dlBtn.href = links.githubUrl;
      dlBtn.textContent = t.obDoneDownloadBtn;
    }
    setText("ob-upgrade-feedback", ob.upgradeMsg || (effPlan.priceEur === 0 ? t.obUpgradeFreeNote : ""));
  }

  function renderMarketplace() {
    const t = I18N[lang];
    const mp = window.BITXU_CATALOG.marketplace;
    if (!mp) return;

    setText("t-mp-eyebrow", t.mpEyebrow);
    setText("t-mp-title", t.mpTitle);
    setText("t-mp-lead", t.mpLead);
    setText("t-mp-layer-services", t.mpLayerServices);
    setText("t-mp-layer-hardware", t.mpLayerHardware);
    setText("t-mp-partner-badge", t.mpPartnerBadge);
    setText("t-mp-partner-title", t.mpPartnerTitle);
    setText("t-mp-partner-desc", t.mpPartnerDesc);
    setText("t-mp-step-1", t.mpStep1);
    setText("t-mp-step-2", t.mpStep2);
    setText("t-mp-step-3", t.mpStep3);
    setText("t-mp-partner-note", t.mpPartnerNote);

    const catLabels = {
      all: t.mpFilterAll,
      server: t.mpFilterServer,
      storage: t.mpFilterStorage,
      media: t.mpFilterMedia,
      business: t.mpFilterBusiness,
      ai: t.mpFilterAi
    };

    const filtersEl = document.getElementById("mp-filters");
    if (filtersEl) {
      filtersEl.innerHTML = mp.categories
        .map(
          (catId) =>
            '<button type="button" class="mp-filter-btn' +
            (mpFilter === catId ? " active" : "") +
            '" data-mp-cat="' + catId + '" role="tab" aria-selected="' +
            (mpFilter === catId ? "true" : "false") + '">' +
            (catLabels[catId] || catId) +
            "</button>"
        )
        .join("");
      filtersEl.querySelectorAll("button[data-mp-cat]").forEach((btn) => {
        btn.addEventListener("click", () => {
          mpFilter = btn.dataset.mpCat;
          renderMarketplace();
        });
      });
    }

    const grid = document.getElementById("marketplace-grid");
    if (!grid) return;
    const visible = mp.items.filter((item) => mpFilter === "all" || item.category === mpFilter);
    grid.innerHTML = visible
      .map((item) => {
        const makerLbl = item.makerType === "official" ? t.mpMakerOfficial : t.mpMakerThirdParty;
        return (
          '<article class="mp-card">' +
            '<div class="mp-card-head">' +
              '<span class="mp-icon" aria-hidden="true">' + item.icon + "</span>" +
              '<div class="mp-badges">' +
                '<span class="mp-maker-pill">' + makerLbl + "</span>" +
                '<span class="chip mp-coming-pill">' + t.mpComingSoon + "</span>" +
              "</div>" +
            "</div>" +
            "<h3>" + item.title[lang] + "</h3>" +
            '<div class="mp-replaces"><strong>' + t.mpReplacesLbl + "</strong> " + item.replaces[lang] + "</div>" +
            '<p class="mp-pitch">' + item.pitch[lang] + "</p>" +
            '<div class="mp-specs"><strong>' + t.mpHardwareLbl + ":</strong> " + item.specs[lang] + "</div>" +
            '<div class="mp-cross-sell">' + item.bridgeNote[lang] + "</div>" +
            '<button type="button" class="btn mp-cta-disabled" disabled aria-disabled="true">' + t.mpCardBtn + "</button>" +
          "</article>"
        );
      })
      .join("");
  }

  function renderPricing() {
    const t = I18N[lang];
    setText("t-pricing-eyebrow", t.pricingEyebrow);
    setText("t-pricing-title", t.pricingTitle);
    setText("t-pricing-lead", t.pricingLead);
    setText("t-pricing-selfhost-note", t.pricingSelfhostNote);

    const grid = document.getElementById("pricing-grid");
    if (!grid) return;
    grid.innerHTML = window.BITXU_CATALOG.plans
      .map((p) => {
        const isCustom = p.priceEur === null;
        const priceHtml = isCustom
          ? '<div class="price-big">' + p.customPriceLabel[lang] + "</div>"
          : '<div class="price-big">' + fmtPlanPrice(p.priceEur, t.decimalSep || ",") + "<span>" + t.pricingPerMo + "</span></div>";
        const ctaLabel = p.priceEur === 0 ? t.pricingFreeCta : isCustom ? t.pricingCustomCta : t.pricingCta;
        return (
          '<article class="price-card' + (p.highlight ? " featured" : "") + '">' +
          '<div class="chip-row" style="margin-top:0;margin-bottom:4px;">' +
          '<span class="chip' + (p.badgeTone === "ok" ? " ok" : "") + '">' + p.badge[lang] + "</span></div>" +
          "<h3>" + p.name[lang] + "</h3>" +
          priceHtml +
          "<p>" + p.storageLabel[lang] + "</p>" +
          "<p>" + p.tagline[lang] + "</p>" +
          "<ul>" + p.features[lang].map((f) => "<li>" + f + "</li>").join("") + "</ul>" +
          '<button type="button" class="btn ' + (p.priceEur === 0 ? "btn-primary" : "btn-secondary") +
          '" data-pick-plan="' + p.id + '">' + ctaLabel + "</button>" +
          "</article>"
        );
      })
      .join("");

    grid.querySelectorAll("button[data-pick-plan]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const pid = btn.dataset.pickPlan;
        if (pid === "tier-free") {
          ob.path = "free";
        } else {
          ob.path = "cloud";
          ob.selectedPlanId = pid;
        }
        ob.step = ob.email && slugify(ob.slug).length >= 3 ? 2 : 1;
        renderOnboarding();
        const section = document.getElementById("onboarding");
        if (section && section.scrollIntoView) section.scrollIntoView({ behavior: "smooth" });
      });
    });
  }

  const BIGTECH_PER_USER = 20;

  function selectSpacePlan(_seats, userGb) {
    let storageName = "Bitxu Backup S3 · 5 TB (BX21)";
    let capacityGb = 5000;
    let storagePrice = 24;

    if (userGb <= 5000) {
      storageName = "Bitxu Backup S3 · 5 TB (BX21)";
      capacityGb = 5000;
      storagePrice = 24;
    } else if (userGb <= 10000) {
      storageName = "Bitxu Backup S3 · 10 TB (BX31)";
      capacityGb = 10000;
      storagePrice = 45;
    } else if (userGb <= 20000) {
      storageName = "Bitxu Backup S3 · 20 TB (BX41)";
      capacityGb = 20000;
      storagePrice = 89;
    } else {
      const boxes = Math.ceil(userGb / 20000);
      storageName = boxes + "× Bitxu Backup S3 · 20 TB (BX41)";
      capacityGb = boxes * 20000;
      storagePrice = boxes * 89;
    }

    return {
      name: storageName,
      capacityGb: capacityGb,
      storagePrice: storagePrice,
      computeCost: 0,
      price: storagePrice
    };
  }

  function fmtEur(value, sep) {
    return value.toFixed(2).replace(".", sep) + " €";
  }

  function fmtEurCompact(value, sep) {
    const fixed = Number.isInteger(value) ? String(value) : value.toFixed(2).replace(".", sep);
    return fixed + " €";
  }

  function updateCalc() {
    const t = I18N[lang];
    const sep = t.decimalSep || ",";
    const seats = Number(document.getElementById("seats-slider").value || 10);
    const gbPerUser = Number(document.getElementById("gb-slider").value || 50);
    setText("seats-val", seats);
    setText("gb-val", gbPerUser);

    const userGb = seats * gbPerUser;
    const plan = selectSpacePlan(seats, userGb);
    const availableGb = plan.capacityGb;
    const availablePerUserGb = Math.max(0, Math.floor(availableGb / seats));
    const freeGb = Math.max(0, availableGb - userGb);
    const usedPct = Math.min(100, Math.round((userGb / availableGb) * 100));

    const bitxuMonthly = plan.price;
    const bitxuPerUser = bitxuMonthly / seats;
    const bitxuYearly = Math.round(bitxuMonthly * 12 * 100) / 100;

    const bigtechPerUser = BIGTECH_PER_USER;
    const bigtechMonthly = seats * BIGTECH_PER_USER;
    const bigtechYearly = bigtechMonthly * 12;

    const savedMonthly = Math.max(0, Math.round((bigtechMonthly - bitxuMonthly) * 100) / 100);
    const savedYearly = Math.round(savedMonthly * 12 * 100) / 100;
    const savedPerUser = Math.max(0, bigtechPerUser - bitxuPerUser);
    const savedPct = bigtechMonthly > 0 ? Math.round((savedMonthly / bigtechMonthly) * 100) : 0;

    const moUnitShort = t.moUnit.replace("€", "");
    const yrUnitShort = t.yrUnit.replace("€", "");
    const computeLabel = plan.computeCost > 0 ? t.calcTeamNodeLbl : t.calcSharedComputeLbl;

    setText("calc-bt-user", fmtEur(bigtechPerUser, sep) + t.calcBtPerUserSuffix);
    setText(
      "calc-bt-total",
      t.calcBtTotalPrefix + " " + fmtEurCompact(bigtechMonthly, sep) + moUnitShort + " (" + fmtEurCompact(bigtechYearly, sep) + yrUnitShort + ")"
    );

    setText("calc-bx-user", fmtEur(bitxuPerUser, sep) + t.calcPerUserSuffix);
    setText(
      "calc-bx-total",
      t.calcTotalPrefix + " " + fmtEurCompact(bitxuMonthly, sep) + moUnitShort + " (" + fmtEurCompact(bitxuYearly, sep) + yrUnitShort + ")"
    );
    setText(
      "calc-bx-breakdown",
      computeLabel + " + " + plan.name + " (" + fmtEurCompact(plan.storagePrice, sep) + ")"
    );

    setText("calc-save-pct", "-" + savedPct + "%");
    setText("calc-save-user", fmtEur(savedPerUser, sep) + t.calcPerUserSuffix);
    setText("calc-save-month", fmtEurCompact(savedMonthly, sep) + moUnitShort + " " + t.calcSavedSuffix);
    setText("calc-save-year", fmtEurCompact(savedYearly, sep) + yrUnitShort + " " + t.calcSavedSuffix);

    setText("calc-gb-needed", userGb + " GB");
    setText("calc-gb-formula", seats + " × " + gbPerUser + " GB · " + computeLabel);
    setText("calc-gb-available", availableGb + " GB");
    setText("calc-gb-avail-detail", plan.name + " (~" + availablePerUserGb + " GB " + t.calcUsablePerUserLbl + ")");
    setText("calc-gb-free", freeGb + " GB");
    setText("calc-gb-pct", usedPct + "% " + t.calcUsedLbl);
    const fill = document.getElementById("calc-gb-bar-fill");
    if (fill) fill.style.width = usedPct + "%";
  }

  function render() {
    const t = I18N[lang];
    document.documentElement.lang = lang;
    document.title = t.docTitle;

    setText("t-nav-manifesto", t.navManifesto);
    setText("t-nav-audiences", t.navAudiences);
    setText("t-nav-roadmap", t.navRoadmap);
    setText("t-nav-pricing", t.navPricing);
    setText("t-nav-marketplace", t.navMarketplace);
    setText("t-nav-onboarding", t.navOnboarding);
    setText("t-nav-oss", t.navOss);

    setText("t-eyebrow", t.eyebrow);
    setText("t-h1", t.h1);
    setText("t-hero-sub", t.heroSub);
    setText("t-cta-primary", t.ctaPrimary);
    setText("t-cta-secondary", t.ctaSecondary);
    setText("t-hero-pill-1", t.heroPill1);
    setText("t-hero-pill-2", t.heroPill2);
    setText("t-hero-pill-3", t.heroPill3);

    setText("btn-fx-sovereign", t.fxSovereign);
    setText("btn-fx-captive", t.fxCaptive);
    setText("btn-fx-unplug", t.fxUnplug);
    setText("btn-fx-swap", t.fxSwap);
    setText("t-fx-hint", t.fxHint);

    setText("t-man-eyebrow", t.manEyebrow);
    setText("t-man-title", t.manTitle);
    setText("t-man-lead", t.manLead);
    setText("t-man-pill-note", t.manPillNote);
    setText("t-man-c1-h", t.manC1H);
    setText("t-man-c1-p", t.manC1P);
    setText("t-man-c2-h", t.manC2H);
    setText("t-man-c2-p", t.manC2P);
    setText("t-man-c3-h", t.manC3H);
    setText("t-man-c3-p", t.manC3P);

    setText("t-why-eyebrow", t.whyEyebrow);
    setText("t-why-title", t.whyTitle);
    setText("t-why-lead", t.whyLead);

    setText("t-aud-eyebrow", t.audEyebrow);
    setText("t-aud-title", t.audTitle);
    setText("t-aud-lead", t.audLead);

    setText("t-road-eyebrow", t.roadEyebrow);
    setText("t-road-title", t.roadTitle);
    setText("t-road-lead", t.roadLead);

    setText("t-packs-title", t.packsTitle);
    setText("t-packs-lead", t.packsLead);
    setText("t-topo-title", t.topoTitle);
    setText("btn-topo-home", t.topoHome);
    setText("btn-topo-vps", t.topoVps);
    setText("btn-topo-hybrid", t.topoHybrid);

    setText("t-calc-title", t.calcTitle);
    setText("t-calc-subtitle", t.calcSubtitle);
    setText("t-calc-label", t.calcLabel);
    setText("t-calc-gb-label", t.calcGbLabel);
    setText("t-calc-bt-title", t.calcBtTitle);
    setText("t-calc-bt-note", t.calcBtNote);
    setText("t-calc-bx-title", t.calcBxTitle);
    setText("t-calc-save-title", t.calcSaveTitle);
    setText("t-calc-gb-needed-lbl", t.calcGbNeededLbl);
    setText("t-calc-gb-avail-lbl", t.calcGbAvailLbl);
    setText("t-calc-gb-free-lbl", t.calcGbFreeLbl);
    setText("t-calc-disclaimer", t.calcDisclaimer);

    setText("t-repl-title", t.replTitle);
    setText("t-repl-lead", t.replLead);
    setText("t-repl-th-area", t.replThArea);
    setText("t-repl-th-oss", t.replThOss);
    setText("t-comp-title", t.compTitle);
    setText("t-comp-th-dim", t.compThDim);
    setText("t-comp-th-bt", t.compThBt);
    setText("t-comp-th-bx", t.compThBx);
    setText("t-tech-title", t.techTitle);
    setText("t-tech-h1", t.techH1);
    setText("t-tech-p1", t.techP1);
    setText("t-tech-h2", t.techH2);
    setText("t-tech-cmd", t.techCmd);
    setText("t-footer", t.footer);

    ["home", "vps", "hybrid"].forEach((k) => {
      const btn = document.getElementById("btn-topo-" + k);
      if (btn) btn.classList.toggle("active", k === topo);
    });

    const td = window.BITXU_CATALOG.topologies[topo];
    setText("topo-domain", td.domain[lang]);
    setText("topo-ble", td.ble ? "BLE: ON" : "BLE: OFF");
    setText("topo-summary", td.summary[lang]);
    document.getElementById("topo-steps").innerHTML = td.steps[lang]
      .map((s) => '<span class="chip ok">' + s + "</span>")
      .join("");

    document.getElementById("packs-grid").innerHTML = window.BITXU_CATALOG.packs
      .map(
        (p) =>
          '<article class="card">' +
          '<div class="chip-row" style="margin-top:0;margin-bottom:10px;">' +
          p.profiles.map((pr) => '<span class="chip">' + pr + "</span>").join("") +
          '<span class="chip ok">' + p.identity[lang] + "</span>" +
          "</div>" +
          "<h3>" + p.name[lang] + "</h3>" +
          "<p>" + p.tagline[lang] + "</p>" +
          '<ul class="pack-list">' +
          p.modules.map((m) => "<li><strong>" + m.name[lang] + "</strong></li>").join("") +
          "</ul>" +
          '<div class="chip-row"><span class="chip">' + p.specs[lang] + "</span></div>" +
          "</article>"
      )
      .join("");

    document.getElementById("repl-tbody").innerHTML = window.BITXU_CATALOG.replacements
      .map(
        (r) =>
          "<tr>" +
          "<td><strong>" + r.area[lang] + "</strong></td>" +
          "<td>" + r.bigtech + "</td>" +
          "<td><strong>" + r.bitxu[lang] + "</strong></td>" +
          "<td><code>" + r.oss + "</code></td>" +
          "</tr>"
      )
      .join("");

    document.getElementById("comp-tbody").innerHTML = t.compRows
      .map(
        (row) =>
          "<tr><td>" + row[0] + "</td><td>" + row[1] + "</td><td><strong>" + row[2] + "</strong></td></tr>"
      )
      .join("");

    if (window.BITXU_FX && window.BITXU_FX.setLabels) {
      window.BITXU_FX.setLabels({
        coreTitle: t.fxCoreTitle,
        livingRoom: t.fxLivingRoom,
        orbitTags: t.fxOrbitTags,
        personTitle: t.fxPersonTitle,
        personSubCaptive: t.fxPersonSubCaptive,
        siloPrefix: t.fxSiloPrefix
      });
    }

    renderLangMenu();
    updateFxTelemetry();
    renderWhyDifferent();
    renderAudiences();
    renderRoadmap();
    renderOnboarding();
    renderPricing();
    renderMarketplace();
    updateCalc();
  }

  async function provisionWorkspace() {
    ob.busy = true;
    ob.upgradeMsg = "";
    renderOnboarding();

    const slug = slugify(ob.slug) || "bitxu-space";
    const apiBase = (window.BITXU_ONBOARDING_API || window.BITXU_CATALOG.onboarding.links.backupApiDefault).replace(/\/$/, "");
    const targetPlan = getEffectiveOnboardingPlan();
    ob.recoveryKey = generateRecoveryKey();

    try {
      const controller = new AbortController();
      const timer = setTimeout(() => controller.abort(), 3500);
      const resp = await fetch(apiBase + "/api/instances", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          instance_id: slug,
          email: ob.email.trim(),
          plan_id: targetPlan.id
        }),
        signal: controller.signal
      });
      clearTimeout(timer);
      if (resp.ok) {
        const data = await resp.json();
        ob.provisioned = {
          mode: "live",
          bucket: data.s3_bucket || ("bitxu-" + slug),
          endpoint: data.s3_endpoint || apiBase,
          instanceToken: data.instance_token || null,
          planId: data.plan_id || targetPlan.id
        };
      } else {
        throw new Error("HTTP " + resp.status);
      }
    } catch (_err) {
      ob.provisioned = {
        mode: "preview",
        bucket: "bitxu-" + slug,
        endpoint: apiBase,
        instanceToken: null,
        planId: targetPlan.id
      };
    }

    try {
      window.localStorage.setItem("bitxu_billing_session", JSON.stringify({
        slug: slug,
        email: ob.email.trim(),
        location: ob.selectedLocation,
        provisioned: ob.provisioned
      }));
    } catch (_err) {}

    ob.busy = false;
    ob.copied = false;
    ob.step = 4;
    renderOnboarding();
    if (ob.provisioned && ob.provisioned.mode === "live" && ob.provisioned.instanceToken) {
      refreshBillingState();
    }
  }

  function renderBillingPanel() {
    const t = I18N[lang];
    setText("t-ob-billing-title", t.obBillingTitle);
    setText("t-ob-billing-role-note", t.obBillingRoleNote);
    setText("btn-ob-refresh-billing", t.obRefreshBillingBtn);
    setText("t-ob-invoices-title", t.obInvoicesTitle);

    const graceEl = document.getElementById("ob-grace-banner");
    const metaEl = document.getElementById("ob-billing-meta");
    const invEl = document.getElementById("ob-invoices-list");
    const sub = ob.billingSub;

    if (graceEl) {
      if (sub && sub.subscription_status === "past_due_grace") {
        graceEl.hidden = false;
        graceEl.textContent = t.obGraceAlertFmt.replace("{deadline}", String(sub.grace_deadline_at || "").slice(0, 16).replace("T", " "));
      } else {
        graceEl.hidden = true;
      }
    }
    if (metaEl) {
      if (sub) {
        const nextCharge = sub.next_charge_at ? String(sub.next_charge_at).slice(0, 10) : "—";
        const boxInfo = (sub.storage_box_type || "none") + " · " + (sub.storage_box_location || ob.selectedLocation);
        metaEl.innerHTML =
          '<span class="chip ok">' + String(sub.subscription_status || "active") + "</span>" +
          "<span>" + t.obNextChargeLbl + " <code>" + nextCharge + "</code></span>" +
          "<span>Hetzner: <code>" + boxInfo + "</code></span>";
      } else {
        metaEl.innerHTML = '<span class="chip">' + ob.selectedLocation + "</span><span>" + t.obNextChargeLbl + " <code>25</code></span>";
      }
    }
    if (invEl) {
      const list = ob.invoices || [];
      if (!list.length) {
        invEl.innerHTML = '<div class="calc-meta">' + t.obNoInvoices + "</div>";
      } else {
        invEl.innerHTML = list.map((inv) => {
          const amt = (((inv.amount_paid_cents || inv.amount_due_cents || 0) / 100)).toFixed(2);
          const cur = String(inv.currency || "eur").toUpperCase();
          const dt = String(inv.created_at || "").slice(0, 10);
          return (
            '<div class="ob-inv-row">' +
              "<div><strong>" + (inv.number || inv.invoice_id) + "</strong> · " + amt + " " + cur + " · " + dt + ' <span class="chip">' + inv.status + "</span></div>" +
              '<div class="ob-inv-actions">' +
                '<button type="button" class="btn btn-secondary btn-sm" data-dl-inv="' + inv.invoice_id + '">' + t.obDownloadPdfBtn + "</button>" +
                (inv.hosted_invoice_url ? '<a class="btn btn-secondary btn-sm" href="' + inv.hosted_invoice_url + '" target="_blank" rel="noopener noreferrer">' + t.obViewStripeBtn + "</a>" : "") +
              "</div>" +
            "</div>"
          );
        }).join("");
        invEl.querySelectorAll("button[data-dl-inv]").forEach((btn) => {
          btn.addEventListener("click", () => downloadInvoicePdf(btn.dataset.dlInv));
        });
      }
    }
  }

  async function refreshBillingState() {
    if (!ob.provisioned || !ob.provisioned.instanceToken) return;
    const apiBase = (ob.provisioned.endpoint || window.BITXU_ONBOARDING_API || window.BITXU_CATALOG.onboarding.links.backupApiDefault).replace(/\/$/, "");
    const headers = { "Authorization": "Bearer " + ob.provisioned.instanceToken };
    try {
      const [subResp, invResp] = await Promise.all([
        fetch(apiBase + "/api/billing/subscription", { headers }),
        fetch(apiBase + "/api/billing/invoices", { headers })
      ]);
      if (subResp.ok) ob.billingSub = await subResp.json();
      if (invResp.ok) {
        const d = await invResp.json();
        ob.invoices = d.invoices || [];
      }
    } catch (_err) {}
    renderBillingPanel();
  }

  async function openBillingPortal() {
    const t = I18N[lang];
    if (ob.provisioned && ob.provisioned.mode === "live" && ob.provisioned.instanceToken) {
      try {
        const apiBase = (ob.provisioned.endpoint || window.BITXU_ONBOARDING_API || window.BITXU_CATALOG.onboarding.links.backupApiDefault).replace(/\/$/, "");
        const resp = await fetch(apiBase + "/api/billing/portal", {
          method: "POST",
          headers: {
            "Content-Type": "application/json",
            "Authorization": "Bearer " + ob.provisioned.instanceToken
          },
          body: JSON.stringify({ return_url: window.location.origin + window.location.pathname + "?billing=portal_return#onboarding" })
        });
        if (resp.ok) {
          const data = await resp.json();
          if (data.portal_url && data.mode === "stripe_live") {
            window.location.href = data.portal_url;
            return;
          }
        }
      } catch (_err) {}
    }
    ob.upgradeMsg = t.obPortalSandbox;
    renderOnboarding();
  }

  async function downloadInvoicePdf(invoiceId) {
    if (!ob.provisioned || !ob.provisioned.instanceToken) return;
    const apiBase = (ob.provisioned.endpoint || window.BITXU_ONBOARDING_API || window.BITXU_CATALOG.onboarding.links.backupApiDefault).replace(/\/$/, "");
    try {
      const resp = await fetch(apiBase + "/api/billing/invoices/" + encodeURIComponent(invoiceId) + "/pdf", {
        headers: { "Authorization": "Bearer " + ob.provisioned.instanceToken }
      });
      if (!resp.ok) return;
      const blob = await resp.blob();
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "bitxu-invoice-" + invoiceId + ".pdf";
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
    } catch (_err) {}
  }

  async function triggerUpgradeCheckout() {
    const t = I18N[lang];
    const desiredPlan = ob.path === "cloud" ? getPlanById(ob.selectedPlanId) : getPlanById("tier-5tb");
    ob.upgradeMsg = t.obUpgradePending;
    renderOnboarding();

    if (ob.provisioned && ob.provisioned.mode === "live" && ob.provisioned.instanceToken) {
      try {
        const apiBase = (ob.provisioned.endpoint || window.BITXU_ONBOARDING_API || window.BITXU_CATALOG.onboarding.links.backupApiDefault).replace(/\/$/, "");
        const retBase = window.location.origin + window.location.pathname;
        const resp = await fetch(apiBase + "/api/billing/checkout", {
          method: "POST",
          headers: {
            "Content-Type": "application/json",
            "Authorization": "Bearer " + ob.provisioned.instanceToken
          },
          body: JSON.stringify({
            plan_id: desiredPlan.id,
            location: ob.selectedLocation,
            success_url: retBase + "?billing=success#onboarding",
            cancel_url: retBase + "?billing=canceled#onboarding"
          })
        });
        if (resp.ok) {
          const data = await resp.json();
          if (data.checkout_url && data.mode === "stripe_live") {
            window.location.href = data.checkout_url;
            return;
          }
        }
      } catch (_err) {
        // Fallback to preview message below
      }
    }

    ob.upgradeMsg = t.obUpgradeSandbox
      .replace("{plan}", desiredPlan.name[lang])
      .replace("{price}", fmtPlanPrice(desiredPlan.priceEur, t.decimalSep || ","));
    renderOnboarding();
  }

  function setupScrollReveals() {
    const els = document.querySelectorAll("[data-reveal]");
    if (!els.length) return;
    if (typeof IntersectionObserver !== "function") {
      els.forEach((el) => el.classList.add("in-view"));
      return;
    }
    const obs = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("in-view");
            obs.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.08 }
    );
    els.forEach((el) => obs.observe(el));
  }

  window.addEventListener("DOMContentLoaded", () => {
    // 8-language dropdown controls
    const trigger = document.getElementById("lang-trigger");
    const pop = document.getElementById("lang-popover");
    const dropdown = document.getElementById("lang-dropdown");
    if (trigger && pop) {
      trigger.addEventListener("click", (e) => {
        e.stopPropagation();
        const open = pop.hidden;
        pop.hidden = !open;
        trigger.setAttribute("aria-expanded", open ? "true" : "false");
      });
      document.addEventListener("click", (e) => {
        if (dropdown && !dropdown.contains(e.target)) {
          pop.hidden = true;
          trigger.setAttribute("aria-expanded", "false");
        }
      });
      document.addEventListener("keydown", (e) => {
        if (e.key === "Escape") {
          pop.hidden = true;
          trigger.setAttribute("aria-expanded", "false");
        }
      });
    }

    // Sovereign Core interactive FX
    const fxCanvas = document.getElementById("sovereignty-canvas");
    if (window.BITXU_FX && fxCanvas) {
      window.BITXU_FX.init(fxCanvas, (state) => {
        fxState = state;
        updateFxTelemetry();
      });
    }
    const bSov = document.getElementById("btn-fx-sovereign");
    const bCap = document.getElementById("btn-fx-captive");
    const bUnplug = document.getElementById("btn-fx-unplug");
    const bSwap = document.getElementById("btn-fx-swap");
    if (bSov) bSov.addEventListener("click", () => window.BITXU_FX && window.BITXU_FX.setMode("sovereign"));
    if (bCap) bCap.addEventListener("click", () => window.BITXU_FX && window.BITXU_FX.setMode("captive"));
    if (bUnplug) bUnplug.addEventListener("click", () => window.BITXU_FX && window.BITXU_FX.unplugOligarchs());
    if (bSwap) bSwap.addEventListener("click", () => window.BITXU_FX && window.BITXU_FX.swapActiveAi());

    // Topologies & Calculator
    ["home", "vps", "hybrid"].forEach((k) => {
      document.getElementById("btn-topo-" + k).addEventListener("click", () => {
        topo = k;
        render();
      });
    });
    document.getElementById("seats-slider").addEventListener("input", updateCalc);
    document.getElementById("gb-slider").addEventListener("input", updateCalc);

    // Onboarding event wiring
    const emailInput = document.getElementById("ob-email");
    const slugInput = document.getElementById("ob-slug");
    if (emailInput) {
      emailInput.addEventListener("input", () => {
        ob.email = emailInput.value;
      });
    }
    if (slugInput) {
      slugInput.addEventListener("input", () => {
        ob.slug = slugInput.value;
        const t = I18N[lang];
        setText("ob-slug-preview", t.obSlugPreviewPrefix + " " + (slugify(ob.slug) || t.obSlugPlaceholder) + ".is.bitxu.com");
      });
    }

    document.getElementById("btn-ob-next-1").addEventListener("click", () => {
      const t = I18N[lang];
      const errBox = document.getElementById("ob-error-1");
      const cleanEmail = ob.email.trim();
      const cleanSlug = slugify(ob.slug);
      if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(cleanEmail)) {
        errBox.textContent = t.obErrEmail;
        errBox.hidden = false;
        return;
      }
      if (cleanSlug.length < 3) {
        errBox.textContent = t.obErrSlug;
        errBox.hidden = false;
        return;
      }
      ob.slug = cleanSlug;
      errBox.hidden = true;
      ob.step = 2;
      renderOnboarding();
    });

    ["free", "cloud", "selfhost"].forEach((k) => {
      document.getElementById("ob-path-" + k).addEventListener("click", () => {
        ob.path = k;
        renderOnboarding();
      });
    });

    document.getElementById("btn-ob-back-2").addEventListener("click", () => {
      ob.step = 1;
      renderOnboarding();
    });
    document.getElementById("btn-ob-next-2").addEventListener("click", () => {
      ob.step = 3;
      renderOnboarding();
    });
    document.getElementById("btn-ob-back-3").addEventListener("click", () => {
      ob.step = 2;
      renderOnboarding();
    });
    document.getElementById("btn-ob-finish").addEventListener("click", () => {
      if (!ob.busy) provisionWorkspace();
    });

    document.getElementById("btn-zk-copy").addEventListener("click", async () => {
      if (!ob.recoveryKey) return;
      try {
        await navigator.clipboard.writeText(ob.recoveryKey);
        ob.copied = true;
        renderOnboarding();
      } catch (_err) {
        ob.copied = false;
      }
    });

    document.getElementById("btn-zk-download").addEventListener("click", () => {
      if (!ob.recoveryKey) return;
      const slug = slugify(ob.slug) || "bitxu-space";
      const content =
        "bitXu.com — Zero-Knowledge Recovery Key\n" +
        "Space: " + slug + ".is.bitxu.com\n" +
        "Email: " + ob.email + "\n" +
        "Key: " + ob.recoveryKey + "\n" +
        "Keep this offline. Bitxu cannot recover this key.\n";
      const blob = new Blob([content], { type: "text/plain;charset=utf-8" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "bitxu-recovery-" + slug + ".txt";
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
    });

    document.querySelectorAll("#ob-loc-pills button[data-loc]").forEach((btn) => {
      btn.addEventListener("click", () => {
        ob.selectedLocation = btn.dataset.loc;
        renderOnboarding();
      });
    });
    document.getElementById("btn-ob-upgrade").addEventListener("click", triggerUpgradeCheckout);
    const portalBtn = document.getElementById("btn-ob-portal");
    if (portalBtn) portalBtn.addEventListener("click", openBillingPortal);
    const refBtn = document.getElementById("btn-ob-refresh-billing");
    if (refBtn) refBtn.addEventListener("click", refreshBillingState);

    try {
      const savedRaw = window.localStorage.getItem("bitxu_billing_session");
      const params = new URLSearchParams(window.location.search);
      const bState = params.get("billing");
      if (savedRaw) {
        const saved = JSON.parse(savedRaw);
        if (saved && saved.provisioned) {
          ob.slug = saved.slug || "";
          ob.email = saved.email || "";
          ob.selectedLocation = saved.location || "fsn1";
          ob.provisioned = saved.provisioned;
          if (bState) {
            ob.step = 4;
            const t = I18N[lang];
            if (bState === "success") ob.upgradeMsg = t.obCheckoutSuccess;
            else if (bState === "canceled") ob.upgradeMsg = t.obCheckoutCanceled;
            else if (bState === "portal_return") ob.upgradeMsg = t.obPortalReturned;
            refreshBillingState();
          }
        }
      }
    } catch (_err) {}

    document.getElementById("btn-ob-restart").addEventListener("click", () => {
      ob.step = 1;
      ob.provisioned = null;
      ob.recoveryKey = "";
      ob.copied = false;
      ob.upgradeMsg = "";
      renderOnboarding();
    });

    render();
    setupScrollReveals();
  });
})();
