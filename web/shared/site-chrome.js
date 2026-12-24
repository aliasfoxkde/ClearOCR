const GITHUB = "https://github.com/aliasfoxkde/ClearOCR";

class ClearOcrSiteNav extends HTMLElement {
  connectedCallback() {
    const base = this.getAttribute("base") || "./";
    const mode = this.getAttribute("mode") || "public";
    const appMode = mode === "app";
    this.attachShadow({ mode: "open" });
    this.shadowRoot.innerHTML = `
      <style>
        *,*::before,*::after{box-sizing:border-box}:host{display:block;width:100%;font:inherit;color:inherit}
        header{display:flex;align-items:center;gap:28px;min-height:64px}
        .brand{display:inline-flex;align-items:center;gap:10px;color:inherit;text-decoration:none;font-weight:800;white-space:nowrap}
        .brand b{display:grid;place-items:center;width:31px;height:31px;border-radius:9px;background:#a9f35a;color:#14200e;font-size:18px}
        .brand b span{display:none}
        nav{display:flex;align-items:center;gap:clamp(12px,2.2vw,28px);margin-inline:auto}
        nav a,.app-links a{color:inherit;text-decoration:none;font-size:13px;font-weight:600;opacity:.78}
        nav a:hover,.app-links a:hover{opacity:1;color:#a9f35a}
        nav a[aria-current=page]{opacity:1;color:#a9f35a}
        .launch{padding:10px 15px;border:1px solid currentColor;border-radius:8px;text-decoration:none;color:inherit;font-size:13px;font-weight:750;white-space:nowrap}
        .launch:hover{border-color:#a9f35a;color:#a9f35a}
        .app-header{min-height:68px;padding:0 clamp(16px,4vw,58px);border-bottom:1px solid #ffffff17;background:#0d141d}
        .app-links{display:flex;align-items:center;gap:20px}
        .product-nav{margin-inline:auto}
        .actions{display:flex;align-items:center;gap:10px}
        ::slotted(.desktop-nav){height:68px}
        ::slotted(.top-actions){display:flex;align-items:center;gap:10px}
        @media(max-width:960px){header{gap:16px}.app-links{gap:12px}::slotted(.desktop-nav){display:none}}
        @media(max-width:520px){header{min-height:58px;gap:10px}.brand{gap:6px;font-size:12px}.brand b{width:25px;height:25px}.public-header{height:auto;min-height:66px;flex-wrap:wrap;padding:8px 0}.public-header nav{order:3;width:100%;justify-content:space-between;margin:0;padding:3px 0 5px}.app-header{padding:0 11px}.app-links{gap:5px}.app-links a{font-size:11px}.launch{padding:8px 9px;font-size:12px}}
      </style>
      <header class="${appMode ? "app-header" : "public-header"}">
        <a class="brand" href="${base}" aria-label="ClearOCR home"><b>C<span>.</span></b> ClearOCR</a>
        ${appMode ? `<div class="product-nav"><slot name="product-nav"></slot></div><nav class="app-links" aria-label="Project navigation"><a href="${base}">Home</a><a href="${base}docs/">Docs</a><a href="${GITHUB}">GitHub</a></nav><div class="actions"><slot name="actions"></slot></div>` : `<nav aria-label="Project navigation"><a href="${base}#approach">Approach</a><a href="${base}#features">Features</a><a href="${base}docs/" ${this.getAttribute("current") === "docs" ? 'aria-current="page"' : ""}>Docs</a><a href="${GITHUB}">GitHub</a></nav><a class="launch" href="${base}app/">Web app ↗</a>`}
      </header>`;
  }
}

class ClearOcrSiteFooter extends HTMLElement {
  connectedCallback() {
    const base = this.getAttribute("base") || "./";
    const mode = this.getAttribute("mode") || "public";
    const description = mode === "app" ? "Your local working documents stay in this browser." : "Local-first OCR. Open development. Honest about its limits.";
    this.attachShadow({ mode: "open" });
    this.shadowRoot.innerHTML = `
      <style>
        :host{display:block;color:inherit;font:inherit}
        footer{border-top:1px solid #ffffff18;padding:26px clamp(16px,5vw,72px) 18px;background:#0d141d}
        .grid{display:grid;grid-template-columns:minmax(190px,1.3fr) repeat(3,minmax(120px,.7fr));gap:30px;max-width:1320px;margin:0 auto}
        .brand{display:inline-flex;align-items:center;gap:9px;color:inherit;text-decoration:none;font-weight:800}
        .brand b{display:grid;place-items:center;width:29px;height:29px;border-radius:8px;background:#a9f35a;color:#14200e}
        p{max-width:280px;margin:10px 0;color:#a9b6c3;font-size:13px;line-height:1.6}
        h2{margin:2px 0 11px;color:#a9b6c3;font-size:12px;letter-spacing:.08em;text-transform:uppercase}
        .links{display:grid;gap:9px}
        .links a{width:max-content;max-width:100%;color:#e0e8ef;text-decoration:none;font-size:13px}
        .links a:hover{color:#a9f35a}
        .bottom{display:flex;justify-content:space-between;gap:15px;max-width:1320px;margin:25px auto 0;padding-top:13px;border-top:1px solid #ffffff12;color:#a9b6c3;font-size:12px}
        @media(max-width:700px){footer{padding:22px 16px 16px}.grid{grid-template-columns:repeat(2,minmax(0,1fr));gap:22px 15px}.grid>section:first-child{grid-column:1/-1}.bottom{flex-direction:column;margin-top:20px}}
      </style>
      <footer><div class="grid"><section><a class="brand" href="${base}"><b>C.</b> ClearOCR</a><p>${description}</p></section><section><h2>Explore</h2><div class="links"><a href="${base}">Home</a><a href="${base}app/">Web app</a><a href="${base}docs/">Documentation</a></div></section><section><h2>Project</h2><div class="links"><a href="${GITHUB}">GitHub repository</a><a href="${GITHUB}/blob/main/ROADMAP.md">Roadmap</a><a href="${GITHUB}/blob/main/THIRD_PARTY_LICENSES.md">Licenses</a></div></section><section><h2>Contribute</h2><div class="links"><a href="${GITHUB}/issues">Issues and discussions</a><a href="${GITHUB}/blob/main/CONTRIBUTE.md">Contribution guide</a><a href="${GITHUB}/releases">Releases</a></div></section></div><div class="bottom"><span>© 2026 ClearOCR contributors · MIT licensed application code</span><span>Local-first by design · Model and third-party terms apply</span></div></footer>`;
  }
}

if (!customElements.get("clearocr-site-nav")) customElements.define("clearocr-site-nav", ClearOcrSiteNav);
if (!customElements.get("clearocr-site-footer")) customElements.define("clearocr-site-footer", ClearOcrSiteFooter);
