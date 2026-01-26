/* Reset & Base */
* {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}

body {
    font-family: var(--font-family);
    line-height: 1.7;
    color: var(--text-color);
    background-color: var(--bg-color);
    font-size: var(--font-size);
}

/* Layout */
.container {
    display: flex;
    max-width: var(--max-width);
    margin: 0 auto;
    min-height: 100vh;
}

/* TOC Sidebar */
.toc-sidebar {
    width: var(--toc-width);
    position: sticky;
    top: 0;
    height: 100vh;
    overflow-y: auto;
    padding: 24px;
    border-right: 1px solid var(--border-color);
    background: var(--card-bg);
    flex-shrink: 0;
}

.toc-title {
    font-size: 14px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.5px;
    color: var(--text-color);
    opacity: 0.7;
    margin-bottom: 16px;
}

.toc-list {
    list-style: none;
}

.toc-list li {
    margin: 4px 0;
}

.toc-list a {
    display: block;
    padding: 6px 12px;
    color: var(--text-color);
    text-decoration: none;
    border-radius: var(--card-radius);
    font-size: 14px;
    transition: all 0.2s ease;
}

.toc-list a:hover {
    background: var(--primary);
    color: white;
}

.toc-list .level-2 { padding-left: 24px; font-size: 13px; opacity: 0.85; }
.toc-list .level-3 { padding-left: 36px; font-size: 12px; opacity: 0.7; }

/* Main Content */
.content {
    flex: 1;
    padding: var(--content-padding);
    max-width: 900px;
}

/* Typography */
h1 {
    font-family: var(--heading-font);
    font-size: 2.5rem;
    font-weight: 700;
    margin-bottom: 8px;
    background: linear-gradient(135deg, var(--primary), var(--g-fun));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
}

h2 {
    font-family: var(--heading-font);
    font-size: 1.5rem;
    font-weight: 600;
    margin: 48px 0 24px;
    padding-bottom: 12px;
    border-bottom: 2px solid var(--border-color);
    color: var(--text-color);
}

h3 {
    font-family: var(--heading-font);
    font-size: 1.25rem;
    font-weight: 600;
    margin: 32px 0 16px;
    color: var(--text-color);
}

h4 {
    font-family: var(--heading-font);
    font-size: 1.1rem;
    font-weight: 600;
    margin: 24px 0 12px;
    color: var(--text-color);
}

p {
    margin: 16px 0;
}

/* Requirement Cards */
.requirement {
    background: var(--card-bg);
    border: 1px solid var(--border-color);
    border-radius: var(--card-radius);
    padding: 20px 24px;
    margin: 16px 0;
    transition: all 0.2s ease;
}

.requirement:hover {
    border-color: var(--primary);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}

.requirement-header {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 12px;
}

.req-id {
    font-family: var(--code-font);
    font-weight: 600;
    font-size: 14px;
}

.req-badge {
    display: inline-flex;
    align-items: center;
    padding: 4px 10px;
    border-radius: 20px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.3px;
    color: white;
}

.req-badge.G-FUN, .req-badge.REQ { background: var(--g-fun); }
.req-badge.G-OPS, .req-badge.NFR { background: var(--g-ops); }
.req-badge.G-BIZ, .req-badge.BIZ { background: var(--g-biz); }
.req-badge.G-DAT, .req-badge.DATA { background: var(--g-dat); }

.requirement-body {
    color: var(--text-color);
    line-height: 1.8;
}

/* RFC 2119 Keywords */
.kw-must {
    background: var(--kw-must);
    color: white;
    padding: 2px 8px;
    border-radius: 4px;
    font-weight: 600;
    font-size: 12px;
}
.kw-should {
    background: var(--kw-should);
    color: white;
    padding: 2px 8px;
    border-radius: 4px;
    font-weight: 600;
    font-size: 12px;
}
.kw-may {
    background: var(--kw-may);
    color: white;
    padding: 2px 8px;
    border-radius: 4px;
    font-weight: 600;
    font-size: 12px;
}

/* Tables */
table {
    width: 100%;
    border-collapse: collapse;
    margin: 20px 0;
    font-size: 14px;
}

th, td {
    padding: 12px 16px;
    text-align: left;
    border: 1px solid var(--border-color);
}

th {
    background: var(--card-bg);
    font-weight: 600;
}

tr:nth-child(even) {
    background: var(--card-bg);
}

/* Code */
code {
    font-family: var(--code-font);
    background: var(--code-bg);
    padding: 2px 6px;
    border-radius: 4px;
    font-size: 0.9em;
}

pre {
    background: var(--code-bg);
    border: 1px solid var(--border-color);
    border-radius: var(--card-radius);
    padding: 16px 20px;
    overflow-x: auto;
    margin: 16px 0;
}

pre code {
    background: none;
    padding: 0;
    font-size: 13px;
    line-height: 1.6;
}

/* Mermaid */
.mermaid {
    background: var(--card-bg);
    border: 1px solid var(--border-color);
    border-radius: var(--card-radius);
    padding: 20px;
    margin: 20px 0;
    text-align: center;
}

/* Lists */
ul, ol {
    margin: 16px 0;
    padding-left: 24px;
}

li {
    margin: 8px 0;
}

/* Blockquote */
blockquote {
    border-left: 4px solid var(--primary);
    margin: 16px 0;
    padding: 12px 20px;
    background: var(--card-bg);
    border-radius: 0 var(--card-radius) var(--card-radius) 0;
}

/* Checkbox */
input[type="checkbox"] {
    margin-right: 8px;
    width: 16px;
    height: 16px;
}

/* Footer */
.footer {
    text-align: center;
    padding: 40px;
    color: var(--text-color);
    opacity: 0.5;
    font-size: 13px;
    border-top: 1px solid var(--border-color);
    margin-top: 60px;
}

.footer a {
    color: var(--primary);
    text-decoration: none;
}

.custom-footer {
    text-align: center;
    padding: 24px;
    border-top: 1px solid var(--border-color);
    background: var(--card-bg);
    font-size: 13px;
    color: var(--text-color);
    opacity: 0.7;
}

/* Responsive */
@media (max-width: 1024px) {
    .toc-sidebar {
        display: none;
    }
    .content {
        padding: 24px;
    }
}

@media (max-width: 768px) {
    h1 { font-size: 1.8rem; }
    h2 { font-size: 1.3rem; }
    .content { padding: 16px; }
    .requirement { padding: 16px; }
}

/* Print */
@media print {
    .toc-sidebar { display: none; }
    .content { max-width: 100%; padding: 0; }
    .requirement { break-inside: avoid; }
}
