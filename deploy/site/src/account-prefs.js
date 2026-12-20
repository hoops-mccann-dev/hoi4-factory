/* Setup defaults: the synced preferences, with the keys, labels and help lines of the shared
 * field list (ACCOUNT-FIELDS.md in HOI4 Agentic Setup), and the value HOI4 Agentic Setup uses
 * when the account has not saved one.
 *
 * The defaults come from the Setup app, not from this page:
 *   assistant          src/App.tsx: aiProvider is "free" while the free assistant relay is set in
 *                      src/free-assistant.json, otherwise "claude_account"
 *   coding_client      the manifest's default_primary client (claude_code), or the first client
 *                      found on the computer (src/App.tsx codingEnvironmentDetectionPatch)
 *   extra_clients      none (the other clients found on the computer, when not chosen)
 *   agent_permissions  src-tauri/src/agent_launch.rs command_permissions_enabled: on unless off
 *   components         the manifest's default profile (core): docs.source is not in it
 *   workflows          none ticked by default
 *   git_mode           src/App.tsx default state: initialize
 *   imagegen_route     the image catalog's default backend: chatgpt_login
 *   portraits_route    src/App.tsx DEFAULT_PORTRAIT_PIPELINE: disabled
 *   models_3d_route    src/tripo-route.ts effectiveTripoRoute: mcp
 *
 * An untouched field stays unset on the server, so the app's own defaults keep applying.
 * Only a real change is saved: a plain value sets the key, and choosing the default again
 * removes it (PATCH with remove), so the app's defaults apply again.
 * extra_clients keeps an empty list as a real saved value (no other clients).
 */
(function (root) {
  'use strict';
  function opts(list) { return list.map(function (o) { return { value: o[0], label: o[1] }; }); }
  var CLIENTS = [['claude_code', 'Claude Code'], ['codex', 'Codex'], ['cursor', 'Cursor'], ['qoder', 'Qoder'], ['opencode', 'OpenCode'],
    ['github_copilot', 'GitHub Copilot (VS Code)'], ['gemini_cli', 'Gemini CLI'], ['antigravity', 'Antigravity'], ['grok_build', 'Grok Build'],
    ['kilo_code', 'Kilo Code'], ['kiro', 'Kiro'], ['qwen_code', 'Qwen Code'], ['cline', 'Cline'], ['devin_desktop', 'Devin Desktop'],
    ['augment', 'Augment (Auggie CLI)'], ['continue', 'Continue'], ['aider', 'Aider']];
  var PREFS = [
    { key: 'assistant', fallback: 'aiProvider', label: 'Setup assistant', help: 'The AI that reads your mod and suggests the setup.',
      default: 'free',
      options: opts([['free', 'Free model (no sign-up needed)'], ['claude_account', 'Claude'], ['codex', 'Codex'], ['gemini_account', 'Gemini (account, experimental)'],
        ['grok_account', 'Grok (account, experimental)'], ['claude', 'Claude API key'], ['gemini', 'Gemini API key'], ['grok', 'Grok API key'],
        ['kimi', 'Kimi'], ['glm', 'GLM'], ['deepseek', 'DeepSeek'], ['openrouter', 'OpenRouter'], ['local', 'Local model'], ['custom', 'Other provider']]) },
    { key: 'coding_client', label: 'Main coding client', help: 'The client your agent runs in.', default: 'claude_code',
      defaultNote: 'Setup uses the client it finds on your computer, or Claude Code when it finds none.',
      options: opts(CLIENTS) },
    // An empty list is a real value here: no other clients.
    { key: 'extra_clients', label: 'Other coding clients', help: 'Setup also writes their files, so you can switch later.', type: 'list', default: [], keepEmpty: true,
      defaultNote: 'Setup adds the other clients it finds on your computer.',
      options: opts(CLIENTS), without: 'coding_client' },
    { key: 'agent_permissions', label: 'Command permissions', help: 'Whether the agent asks before it runs commands in a mod.', default: 'run_without_asking',
      options: opts([['ask_each_time', 'Ask each time'], ['run_without_asking', 'Run without asking']]) },
    { key: 'components', label: 'Components', help: 'The parts ticked when you start a new mod.', type: 'list', default: [], options: opts([['docs.source', 'Source workflow documentation']]) },
    { key: 'workflows', label: 'Workflows', help: 'The workflows ticked when you start a new mod.', type: 'list', default: [], options: opts([['workflow.3d', '3D models'], ['workflow.live_tools', 'HOI4 Live Tools'], ['workflow.super_events', 'Super Events']]) },
    { key: 'git_mode', label: 'Git', help: 'How Setup prepares Git in a new mod.', default: 'initialize', options: opts([['initialize', 'Initialize a Git repository'], ['skip', 'Skip Git setup']]) },
    { key: 'imagegen_route', label: 'Image generation', help: 'Where hoi4-imagegen makes pictures.', default: 'chatgpt_login', options: opts([['chatgpt_login', 'ChatGPT sign-in'], ['openai', 'OpenAI'], ['gemini', 'Gemini'], ['fal', 'fal'], ['comfyui', 'ComfyUI']]) },
    { key: 'portraits_route', label: 'Portraits', help: 'Off, ComfyUI on this computer, or RunPod.', default: 'disabled', options: opts([['disabled', 'Off'], ['local', 'ComfyUI on this computer'], ['runpod', 'RunPod']]) },
    { key: 'models_3d_route', label: '3D models', help: 'Tripo MCP or the Tripo website. The 3D workflow installs Blender and the HOI4 mesh tools either way; a Meshy key is optional.', default: 'mcp', options: opts([['mcp', 'Tripo MCP'], ['website', 'Tripo website']]) }
  ];

  // The value to show: the saved one when there is one, else the app's default.
  function shown(p, saved) {
    if (saved !== undefined && saved !== null && saved !== '') return saved;
    return p.type === 'list' ? null : p.default;
  }
  function isDefault(p, saved) {
    if (saved === undefined || saved === null || saved === '') return true;
    return p.type === 'list' ? false : saved === p.default;
  }
  // What a choice saves: null removes the key (the app's default applies again), else the value.
  // A list that is empty and not keepEmpty removes the key; extra_clients saves its empty list.
  function pick(p, value) {
    if (p.type === 'list') {
      var list = Array.isArray(value) ? value.slice() : [];
      if (!list.length) return p.keepEmpty ? { value: [] } : null;
      return { value: list };
    }
    if (value === undefined || value === null || value === '' || value === p.default) return null;
    return { value: value };
  }
  // Whether a single-choice field is showing the app's default, which the page marks "(default)".
  function atDefault(p, saved) { return p.type !== 'list' && shown(p, saved) === p.default; }
  function summary(p, saved) {
    var list = Array.isArray(saved) ? saved.filter(function (v) { return p.options.some(function (o) { return o.value === v; }); }) : [];
    if (list.length) {
      return { names: list.map(function (v) { var o = p.options.filter(function (x) { return x.value === v; })[0]; return o ? o.label : v; }), text: '' };
    }
    if (Array.isArray(saved) && (saved.length || p.keepEmpty)) return { names: [], text: 'None' };
    return { names: [], text: 'None (default)' };
  }

  var api = { PREFS: PREFS, CLIENTS: CLIENTS, opts: opts, shown: shown, isDefault: isDefault, atDefault: atDefault, pick: pick, summary: summary };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  else root.HFPrefs = api;
})(typeof window !== 'undefined' ? window : this);
