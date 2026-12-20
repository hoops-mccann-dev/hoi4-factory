/* HOI4 Factory sign-in page logic.
 *
 * A plain deferred script: <script src="/src/signin.js" defer></script>. No framework, no build
 * step, no third-party request. It talks only to the accounts API (see signin-notes.md).
 * Passwords are read from the field at submit time, sent once and never logged or stored.
 */
(function () {
  'use strict';

  var DEFAULT_API = 'https://api.hoi4factory.app';
  var PREFIX = '/api/v1';
  var TIMEOUT_MS = 12000;
  var DOWN_TEXT = 'Accounts open soon. You can use every tool without one.';

  var body = document.body;
  var apiBase = (body.getAttribute('data-api') || DEFAULT_API).replace(/\/+$/, '');

  function $(id) {
    return document.getElementById(id);
  }

  var el = {
    signin: $('signin-form'),
    signinEmail: $('signin-email'),
    signinPassword: $('signin-password'),
    signinShow: $('signin-show'),
    signinSubmit: $('signin-submit'),
    signinError: $('signin-error'),
    status: $('signin-status'),
    signup: $('signup-form'),
    signupEmail: $('signup-email'),
    signupPassword: $('signup-password'),
    signupSubmit: $('signup-submit'),
    signupError: $('signup-error'),
    forgot: $('forgot-form'),
    forgotEmail: $('forgot-email'),
    forgotSubmit: $('forgot-submit'),
    forgotDone: $('forgot-done'),
    signedIn: $('signed-in'),
    signedInEmail: $('signed-in-email'),
    signout: $('signout'),
    verifyNote: $('signed-in-verify'), // optional
    resend: $('resend-verification') // optional
  };

  var down = false;
  var account = null;
  var view = 'signin';
  var providers = [];

  // ---------- messages ---------------------------------------------------------------------

  var MESSAGES = {
    invalid_credentials: 'That email address or password is not correct.',
    account_disabled: 'This account is disabled. Contact the maintainer if you think that is a mistake.',
    email_not_verified: 'Verify your email address first. Check your inbox for the link.',
    signup_closed: 'Sign-up is invite-only for now, and this address is not on the list yet.',
    rate_limited: 'Too many attempts. Wait a minute and try again.',
    origin_not_allowed: 'This page is not allowed to use the accounts service. Reload the page and try again.',
    mail_unavailable: 'Password reset is not available yet.',
    conflict: 'An account with this email address already exists. Try signing in instead.',
    email_taken: 'An account with this email address already exists. Try signing in instead.',
    email_exists: 'An account with this email address already exists. Try signing in instead.',
    invalid_token: 'This link is invalid or has expired. Request a new one.',
    unauthenticated: 'Sign in to continue.',
    internal: 'Something went wrong on our side. Try again in a moment.'
  };

  // Sign-in providers, in button order. The page shows only those GET /auth/providers lists.
  var PROVIDERS = ['discord', 'google', 'github'];
  var PROVIDER_NAMES = { discord: 'Discord', google: 'Google', github: 'GitHub' };
  // Where a finished provider sign-in lands, as a path on this site.
  var PROVIDER_RETURN = '/account';
  // The reasons a provider sign-in comes back with, as ?error=<provider>_<reason>.
  var PROVIDER_REASONS = {
    denied: function (n) { return n + ' sign-in was cancelled.'; },
    state_mismatch: function (n) { return 'The ' + n + ' sign-in could not be matched to this browser. Start again.'; },
    not_configured: function (n) { return n + ' sign-in is not available yet.'; },
    email_unavailable: function (n) { return n + ' did not share a verified email address. Verify your address at ' + n + ' and try again, or sign in with your email address.'; },
    email_conflict: function (n) { return 'This email address belongs to an account linked to a different ' + n + ' account. Sign in another way.'; },
    already_linked: function (n) { return 'This ' + n + ' account is already linked to another account.'; },
    code_rejected: function (n) { return n + ' did not accept the sign-in. Start again.'; },
    unreachable: function (n) { return n + ' could not be reached. Try again.'; },
    bad_response: function (n) { return n + ' sent an unexpected answer. Try again later.'; }
  };

  var NETWORK_TEXT = 'Could not reach the accounts service. Check your connection and try again.';
  var SERVER_TEXT = 'Something went wrong on our side. Try again in a moment.';

  function messageFor(result) {
    if (!result || result.network) return NETWORK_TEXT;
    var err = result.error || {};
    var code = err.code || '';
    // The server writes plain messages for field problems (short password, bad address).
    if (code === 'invalid_request' && typeof err.message === 'string' && err.message) {
      return err.message;
    }
    if (MESSAGES[code]) return MESSAGES[code];
    if (result.status === 429) return MESSAGES.rate_limited;
    if (result.status >= 500) return SERVER_TEXT;
    if (typeof err.message === 'string' && err.message) return err.message;
    return 'Something went wrong. Try again.';
  }

  // ---------- fetch ------------------------------------------------------------------------

  // Resolves to {ok, status, data, error} for any HTTP answer, or {network:true} when the
  // request fails, times out or is blocked (a Cloudflare 530 has no CORS headers, so it
  // arrives here too).
  function api(method, path, payload) {
    var controller = typeof AbortController === 'function' ? new AbortController() : null;
    var timer = controller ? setTimeout(function () { controller.abort(); }, TIMEOUT_MS) : null;
    var init = { method: method, credentials: 'include', headers: { Accept: 'application/json' } };
    if (controller) init.signal = controller.signal;
    if (payload !== undefined) {
      init.headers['Content-Type'] = 'application/json';
      init.body = JSON.stringify(payload);
    }
    return fetch(apiBase + PREFIX + path, init).then(function (response) {
      if (timer) clearTimeout(timer);
      var type = response.headers && response.headers.get ? response.headers.get('content-type') || '' : '';
      var parse = type.indexOf('json') >= 0 ? response.json().catch(function () { return null; }) : Promise.resolve(null);
      return parse.then(function (data) {
        return {
          ok: response.ok,
          status: response.status,
          data: data,
          error: data && data.error ? data.error : null
        };
      });
    }, function () {
      if (timer) clearTimeout(timer);
      return { network: true, ok: false, status: 0, data: null, error: null };
    });
  }

  // ---------- small DOM helpers ------------------------------------------------------------

  function setText(node, text) {
    if (node) node.textContent = text || '';
  }

  function show(node, visible) {
    if (!node) return;
    if (visible) node.removeAttribute('hidden');
    else node.setAttribute('hidden', '');
  }

  function showError(node, text) {
    if (!node) return;
    node.textContent = text || '';
    show(node, !!text);
  }

  function clearErrors() {
    showError(el.signinError, '');
    showError(el.signupError, '');
    if (el.forgotDone) show(el.forgotDone, false);
  }

  function busy(form, button, on, label) {
    if (form) form.setAttribute('aria-busy', on ? 'true' : 'false');
    if (button) {
      button.disabled = on || down;
      if (on) {
        button.setAttribute('data-label', button.textContent);
        if (label) button.textContent = label;
      } else if (button.hasAttribute('data-label')) {
        button.textContent = button.getAttribute('data-label');
        button.removeAttribute('data-label');
      }
    }
  }

  function setStatus(text) {
    setText(el.status, text);
  }

  // ---------- views ------------------------------------------------------------------------

  function viewFromHash() {
    var hash = (location.hash || '').replace(/^#/, '');
    if (hash === 'create-account' || hash === 'signup') return 'signup';
    if (hash === 'forgot' || hash === 'forgot-password') return 'forgot';
    return 'signin';
  }

  function render() {
    var resetting = view === 'reset';
    if (view === 'reset') {
      setText($('signin-title'), 'Choose a new password');
      setText($('signin-eyebrow'), 'Password reset');
      setText($('signin-lead'), 'Pick a new password for your HOI4 Factory account.');
    } else if (!account && body.dataset.accounts === 'up') {
      setText($('signin-title'), 'Welcome back');
      setText($('signin-eyebrow'), 'Sign in');
      setText($('signin-lead'), 'Sign in to your HOI4 Factory account. An account is optional.');
    }
    var signedIn = !!account;
    show(el.signedIn, signedIn && !resetting);
    show($('reset-form'), resetting);
    show(el.signin, !signedIn && view === 'signin');
    show(el.signup, !signedIn && view === 'signup');
    show(el.forgot, !signedIn && view === 'forgot');
    renderProviders(!signedIn && !down && (view === 'signin' || view === 'signup'));
    body.dataset.view = resetting ? 'reset' : signedIn ? 'signed-in' : view;
    if (signedIn) {
      setText(el.signedInEmail, account.email);
      show(el.verifyNote, account.email_verified === false);
    }
    var links = document.querySelectorAll('a[data-view]');
    for (var i = 0; i < links.length; i++) {
      var target = links[i].getAttribute('data-view');
      if (target === view && !signedIn) links[i].setAttribute('aria-current', 'page');
      else links[i].removeAttribute('aria-current');
    }
  }

  // Shows the provider buttons the service listed, each linking to its start route.
  function renderProviders(visible) {
    var block = $('providers');
    if (!block) return;
    show(block, visible && providers.length > 0);
    for (var i = 0; i < PROVIDERS.length; i++) {
      var name = PROVIDERS[i];
      var link = $('provider-' + name);
      if (!link) continue;
      var on = providers.indexOf(name) >= 0;
      show(link, on);
      if (name === 'discord') show($('provider-discord-note'), on);
      link.setAttribute('href', apiBase + PREFIX + '/auth/' + name + '/start?return_to=' + encodeURIComponent(PROVIDER_RETURN));
    }
  }

  function loadProviders() {
    return api('GET', '/auth/providers').then(function (r) {
      var list = r.ok && r.data && r.data.providers;
      providers = [];
      if (list && list.length) {
        for (var i = 0; i < PROVIDERS.length; i++) {
          if (list.indexOf(PROVIDERS[i]) >= 0) providers.push(PROVIDERS[i]);
        }
      }
      render();
    });
  }

  function goto(next) {
    view = next;
    clearErrors();
    render();
    var hash = next === 'signup' ? '#create-account' : next === 'forgot' ? '#forgot' : '';
    if (history.replaceState) {
      history.replaceState(null, '', location.pathname + location.search + hash);
    } else {
      location.hash = hash;
    }
    var field = next === 'signup' ? el.signupEmail : next === 'forgot' ? el.forgotEmail : el.signinEmail;
    if (field && !down && field.focus) field.focus();
  }

  function setSignedIn(acct) {
    account = acct;
    if (window.HFAccount) window.HFAccount.set(acct);
    var title = document.getElementById('signin-title');
    if (title) title.textContent = 'You are signed in';
    setText($('signin-eyebrow'), 'Account');
    setText($('signin-lead'), 'Use this account in HOI4 Agentic Setup and in the browser edition.');
    if (el.signinPassword) el.signinPassword.value = '';
    if (el.signupPassword) el.signupPassword.value = '';
    render();
  }

  function setDown() {
    down = true;
    body.dataset.accounts = 'down';
    var forms = [el.signin, el.signup, el.forgot];
    for (var i = 0; i < forms.length; i++) {
      if (!forms[i]) continue;
      forms[i].setAttribute('aria-disabled', 'true');
      var controls = forms[i].querySelectorAll('input, button, select, textarea');
      for (var j = 0; j < controls.length; j++) controls[j].disabled = true;
    }
    setStatus(DOWN_TEXT);
    render();
  }

  // ---------- handlers ---------------------------------------------------------------------

  function onSignin(event) {
    event.preventDefault();
    if (down) return;
    clearErrors();
    var email = el.signinEmail.value.trim();
    var password = el.signinPassword.value;
    if (!email || !password) {
      showError(el.signinError, 'Enter your email address and password.');
      return;
    }
    busy(el.signin, el.signinSubmit, true, 'Signing in...');
    setStatus('Signing in...');
    api('POST', '/auth/signin', { email: email, password: password }).then(function (r) {
      busy(el.signin, el.signinSubmit, false);
      setStatus('');
      if (r.ok && r.data && r.data.account) {
        setSignedIn(r.data.account);
      } else {
        showError(el.signinError, messageFor(r));
        if (el.signinPassword) el.signinPassword.value = '';
      }
    });
  }

  function onSignup(event) {
    event.preventDefault();
    if (down) return;
    clearErrors();
    var email = el.signupEmail.value.trim();
    var password = el.signupPassword.value;
    if (!email) {
      showError(el.signupError, 'Enter your email address.');
      return;
    }
    if (password.length < 10) {
      showError(el.signupError, 'Use a password of at least 10 characters.');
      return;
    }
    busy(el.signup, el.signupSubmit, true, 'Creating account...');
    api('POST', '/auth/signup', { email: email, password: password }).then(function (r) {
      busy(el.signup, el.signupSubmit, false);
      if (r.ok && r.data && r.data.account) {
        setSignedIn(r.data.account);
        if (r.data.verification_email_sent === false) {
          setStatus('Your account is ready. The verification email could not be sent yet.');
        } else {
          setStatus('Your account is ready. Check your inbox for the verification link.');
        }
      } else {
        showError(el.signupError, messageFor(r));
        if (el.signupPassword) el.signupPassword.value = '';
      }
    });
  }

  function onForgot(event) {
    event.preventDefault();
    if (down) return;
    clearErrors();
    var email = el.forgotEmail.value.trim();
    if (!email) {
      showError(el.signinError, '');
      setStatus('Enter your email address.');
      return;
    }
    busy(el.forgot, el.forgotSubmit, true, 'Sending...');
    setStatus('');
    api('POST', '/auth/password-reset/request', { email: email }).then(function (r) {
      busy(el.forgot, el.forgotSubmit, false);
      if (r.ok) {
        // The service answers the same way whether or not the address has an account.
        show(el.forgotDone, true);
      } else if (r.network || r.status >= 500 && !(r.error && r.error.code === 'mail_unavailable')) {
        setStatus(r.network ? NETWORK_TEXT : SERVER_TEXT);
      } else {
        setStatus(messageFor(r));
      }
    });
  }

  function onSignout() {
    if (down) return;
    busy(null, el.signout, true, 'Signing out...');
    api('POST', '/auth/signout').then(function (r) {
      busy(null, el.signout, false);
      if (r.network || r.status >= 500) {
        setStatus('Could not sign out. Check your connection and try again.');
        return;
      }
      account = null;
      if (window.HFAccount) window.HFAccount.clear();
      view = 'signin';
      setStatus('You are signed out.');
      render();
    });
  }

  function onResend() {
    busy(null, el.resend, true, 'Sending...');
    api('POST', '/auth/resend-verification').then(function (r) {
      busy(null, el.resend, false);
      if (r.ok) {
        setStatus(r.data && r.data.already_verified ? 'Your email address is already verified.' : 'Verification email sent. Check your inbox.');
      } else {
        setStatus(messageFor(r));
      }
    });
  }

  function onShow() {
    var field = el.signinPassword;
    var hidden = field.type === 'password';
    field.type = hidden ? 'text' : 'password';
    el.signinShow.setAttribute('aria-pressed', hidden ? 'true' : 'false');
    el.signinShow.setAttribute('aria-label', hidden ? 'Hide password' : 'Show password');
  }

  function onNavClick(event) {
    var node = event.target;
    // Only a link switches the view. The body also carries data-view (for
    // styling), so walking up to "any element with data-view" made every
    // click on the page switch to the sign-in view and focus its email field.
    while (node && node !== document && !(node.tagName === 'A' && node.getAttribute('data-view'))) {
      node = node.parentNode;
    }
    if (!node || node === document) return;
    event.preventDefault();
    goto(node.getAttribute('data-view'));
  }

  // ---------- start ------------------------------------------------------------------------

  // A provider sign-in that did not finish comes back as ?error=<provider>_<reason>.
  function errorFromQuery() {
    var match = /[?&]error=([a-z_]+)/.exec(location.search || '');
    if (!match) return;
    var code = match[1];
    var provider = code.split('_')[0];
    var name = PROVIDER_NAMES[provider];
    var text;
    if (name) {
      var reason = code.slice(provider.length + 1);
      text = PROVIDER_REASONS[reason] ? PROVIDER_REASONS[reason](name) : MESSAGES[reason] || name + ' sign-in did not finish. Try again.';
    } else {
      text = MESSAGES[code] || 'Sign-in did not finish. Try again.';
    }
    showError(el.signinError, text);
    if (history.replaceState && typeof URLSearchParams === 'function') {
      var params = new URLSearchParams(location.search);
      params.delete('error');
      var rest = params.toString();
      history.replaceState(null, '', location.pathname + (rest ? '?' + rest : '') + location.hash);
    }
  }

  // ---------- mail links ---------------------------------------------------------------

  var resetToken = '';

  // Reads verify_token and reset_token once, then removes them from the address.
  function takeTokens() {
    var found = { verify: '', reset: '' };
    if (typeof URLSearchParams !== 'function') return found;
    var params = new URLSearchParams(location.search || '');
    found.verify = params.get('verify_token') || '';
    found.reset = params.get('reset_token') || '';
    if (found.verify || found.reset) {
      params.delete('verify_token');
      params.delete('reset_token');
      var rest = params.toString();
      if (history.replaceState) history.replaceState(null, '', location.pathname + (rest ? '?' + rest : '') + location.hash);
    }
    return found;
  }

  function mailNote(on) { show($('mail-note'), on); }

  function verifyEmail(token) {
    setStatus('Confirming your email address...');
    return api('POST', '/auth/verify-email', { token: token }).then(function (r) {
      if (r.ok) {
        setStatus('Your email address is confirmed.');
        mailNote(true);
      } else if (r.network || r.status >= 500) {
        setStatus(r.network ? NETWORK_TEXT : SERVER_TEXT);
      } else {
        setStatus('This link has expired or was already used. Sign in to send a new one.');
      }
    });
  }

  function onReset(event) {
    event.preventDefault();
    var err = $('reset-error');
    showError(err, '');
    show($('reset-expired'), false);
    var p1 = $('reset-password').value, p2 = $('reset-password2').value;
    if (!p1 || !p2) { showError(err, 'Type your new password twice.'); return; }
    if (p1 !== p2) { showError(err, 'The two passwords are not the same.'); return; }
    var btn = $('reset-submit');
    busy($('reset-form'), btn, true, 'Changing...');
    api('POST', '/auth/password-reset/confirm', { token: resetToken, new_password: p1 }).then(function (r) {
      busy($('reset-form'), btn, false);
      $('reset-password').value = '';
      $('reset-password2').value = '';
      if (r.ok) {
        resetToken = '';
        account = null;
        if (window.HFAccount) window.HFAccount.clear();
        setStatus('Your password is changed. Sign in with your new password.');
        mailNote(true);
        goto('signin');
        return;
      }
      var code = r.error && r.error.code;
      if (code === 'invalid_request' && r.error.message) { showError(err, r.error.message); return; }
      if (!r.network && r.status < 500 && r.status !== 429) {
        showError(err, 'This link has expired or was already used. Reset links work for 30 minutes, once.');
        show($('reset-expired'), true);
        return;
      }
      showError(err, messageFor(r));
    });
  }

  function start() {
    var tokens = takeTokens();
    resetToken = tokens.reset;
    if ($('reset-form')) $('reset-form').addEventListener('submit', onReset);
    if ($('reset-again')) $('reset-again').addEventListener('click', function () { show($('reset-expired'), false); showError($('reset-error'), ''); goto('forgot'); });
    if (el.signin) el.signin.addEventListener('submit', onSignin);
    if (el.signup) el.signup.addEventListener('submit', onSignup);
    if (el.forgot) el.forgot.addEventListener('submit', onForgot);
    if (el.signout) el.signout.addEventListener('click', onSignout);
    if (el.resend) el.resend.addEventListener('click', onResend);
    if (el.signinShow && el.signinPassword) el.signinShow.addEventListener('click', onShow);
    document.addEventListener('click', onNavClick);
    // The header menu signed out on this page: show the form again.
    window.addEventListener('hf-account', function (e) {
      if (!e.detail && account) { account = null; view = 'signin'; setStatus('You are signed out.'); render(); }
    });
    window.addEventListener('hashchange', function () {
      view = viewFromHash();
      clearErrors();
      render();
    });

    view = resetToken ? 'reset' : viewFromHash();
    body.dataset.accounts = 'checking';
    render();
    errorFromQuery();

    (tokens.verify ? verifyEmail(tokens.verify) : Promise.resolve()).then(function () { return api('GET', '/auth/me'); }).then(function (r) {
      if (r.network || r.status >= 500) {
        setDown();
        return;
      }
      body.dataset.accounts = 'up';
      var title = document.getElementById('signin-title');
      if (title && view !== 'reset') title.textContent = 'Welcome back';
      if (r.ok && r.data && r.data.account) {
        setSignedIn(r.data.account);
      } else {
        if (window.HFAccount) window.HFAccount.clear();
        render();
        return loadProviders();
      }
    });
  }

  start();
})();
