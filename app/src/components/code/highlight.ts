// Tiny syntax highlighter for generated files and the recipe (TOML, INI, shell, CSS, JSON, QML).
// Line-based on purpose: fast, safe (everything is escaped) and good enough to read configs.

const esc = (s: string) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const span = (cls: string, s: string) => `<span class="${cls}">${esc(s)}</span>`;

export type Lang = 'toml' | 'ini' | 'sh' | 'css' | 'json' | 'qml' | 'text';

export function langOf(path: string): Lang {
  const name = path.split('/').pop() ?? '';
  if (/\.(toml)$/.test(name)) return 'toml';
  if (/\.(conf|ini|service|timer|network|link|netdev|rules|socket|target|preset|cfg)$/.test(name) || name.startsWith('mkosi') && !name.endsWith('.chroot')) return 'ini';
  if (/\.(sh|zsh|bash)$/.test(name) || name.endsWith('.chroot') || /^\.(zshrc|bashrc|profile)$/.test(name) || name === 'config.fish') return 'sh';
  if (/\.(css|rasi)$/.test(name)) return 'css';
  if (/\.(json|jsonc)$/.test(name)) return 'json';
  if (/\.(qml|js)$/.test(name)) return 'qml';
  if (/hyprland\.conf$|\.conf$/.test(name)) return 'ini';
  return 'text';
}

/** Strings, numbers, booleans and comments in the rest of a line. */
function values(s: string, comment: RegExp | null): string {
  let out = '';
  let i = 0;
  while (i < s.length) {
    const rest = s.slice(i);
    if (comment) {
      const m = rest.match(comment);
      if (m && m.index === 0) return out + span('c', rest);
    }
    const str = rest.match(/^("(?:[^"\\]|\\.)*"?|'[^']*'?)/);
    if (str) { out += span('s', str[0]); i += str[0].length; continue; }
    const num = rest.match(/^(#[0-9a-fA-F]{3,8}\b|0x[0-9a-fA-F]+|-?\d+(?:\.\d+)?(?:ms|s|px|%|M|G)?)\b/);
    if (num && !/[\w.]$/.test(s.slice(0, i))) { out += span('n', num[0]); i += num[0].length; continue; }
    const kw = rest.match(/^(true|false|yes|no|on|off|null|none)\b/);
    if (kw && !/[\w-]$/.test(s.slice(0, i))) { out += span('k', kw[0]); i += kw[0].length; continue; }
    const v = rest.match(/^\$\{?[A-Za-z_][\w]*\}?/);
    if (v) { out += span('v', v[0]); i += v[0].length; continue; }
    out += esc(s[i]);
    i++;
  }
  return out;
}

export function highlightLine(line: string, lang: Lang): string {
  if (lang === 'text') return esc(line);
  const t = line.trimStart();
  const pad = line.slice(0, line.length - t.length);
  if (lang === 'toml' || lang === 'ini' || lang === 'sh') {
    if (/^[#;]/.test(t)) return pad + span('c', t);
  }
  if (lang === 'css' || lang === 'json' || lang === 'qml') {
    if (/^\/\//.test(t) || /^\/?\*/.test(t)) return pad + span('c', t);
  }
  switch (lang) {
    case 'toml':
    case 'ini': {
      const sec = t.match(/^(\[\[?[^\]]*\]\]?)(.*)$/);
      if (sec) return pad + span('h', sec[1]) + values(sec[2], /#/);
      const kv = t.match(/^([\w.\-"$@:/ ]+?)(\s*[=:]\s*|\s+=\s+)(.*)$/);
      if (kv && lang === 'toml') return pad + span('p', kv[1]) + esc(kv[2]) + values(kv[3], /#/);
      const ikv = t.match(/^([A-Za-z_][\w.\-:@/]*)(\s*=\s*)(.*)$/);
      if (ikv) return pad + span('p', ikv[1]) + esc(ikv[2]) + values(ikv[3], /\s#/);
      const hy = t.match(/^([a-z_]+)(\s+)(.*)$/);
      if (hy && lang === 'ini' && /^(exec|exec-once|bind\w*|env|source|monitor|windowrule\w*|layerrule)$/.test(hy[1])) return pad + span('p', hy[1]) + esc(hy[2]) + values(hy[3], /\s#/);
      return pad + values(t, /#/);
    }
    case 'sh': {
      const m = t.match(/^(if|then|else|elif|fi|for|do|done|while|case|esac|function|return|export|local|set|in)\b(.*)$/);
      if (m) return pad + span('k', m[1]) + values(m[2], /\s#/);
      const cmd = t.match(/^([\w./-]+)(.*)$/);
      if (cmd) return pad + span('f', cmd[1]) + values(cmd[2], /\s#/);
      return pad + values(t, /\s#/);
    }
    case 'css': {
      const prop = t.match(/^([\w-]+)(\s*:\s*)(.*)$/);
      if (prop && !t.includes('{')) return pad + span('p', prop[1]) + esc(prop[2]) + values(prop[3], /\/\*/);
      const sel = t.match(/^(.*?)(\s*\{.*)$/);
      if (sel) return pad + span('h', sel[1]) + values(sel[2], /\/\*/);
      return pad + values(t, /\/\*/);
    }
    case 'json': {
      const kv = t.match(/^("(?:[^"\\]|\\.)*")(\s*:\s*)(.*)$/);
      if (kv) return pad + span('p', kv[1]) + esc(kv[2]) + values(kv[3], /\/\//);
      return pad + values(t, /\/\//);
    }
    case 'qml': {
      const kw = t.match(/^(import|property|readonly|signal|function|var|let|const|return|if|else)\b(.*)$/);
      if (kw) return pad + span('k', kw[1]) + values(kw[2], /\/\//);
      const typ = t.match(/^([A-Z]\w*)(\s*\{.*)$/);
      if (typ) return pad + span('h', typ[1]) + values(typ[2], /\/\//);
      const prop = t.match(/^([\w.]+)(\s*:\s*)(.*)$/);
      if (prop) return pad + span('p', prop[1]) + esc(prop[2]) + values(prop[3], /\/\//);
      return pad + values(t, /\/\//);
    }
  }
  return esc(line);
}
