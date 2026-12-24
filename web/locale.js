// Shared Epsilon language preference: URL prefix, signed-in account, this browser, browser languages, English.
(() => {
  const LANGUAGES = ['en', 'nl', 'de'];
  const ACCOUNT = 'https://epsilonkit.id/api/me/preferences';
  const NAME = 'eps_lang';
  const JUST_CHOSEN = 'eps_lang_chosen';

  const known = (value) => (LANGUAGES.includes(value) ? value : null);

  function attempt(action) {
    try {
      return action();
    } catch {
      return null; // Storage can be blocked. The page still works without it.
    }
  }

  function stored() {
    const cookie = document.cookie.match(/(?:^|; )eps_lang=([^;]*)/)?.[1];
    return known(cookie) ?? known(attempt(() => localStorage.getItem(NAME)));
  }

  function store(language) {
    const secure = location.protocol === 'https:' ? '; Secure' : '';
    document.cookie = `${NAME}=${language}; Path=/; Max-Age=31536000; SameSite=Lax${secure}`;
    attempt(() => localStorage.setItem(NAME, language));
  }

  // Signed-out visitors get a 401. A failure of any kind leaves the local choice in place.
  async function account(options) {
    try {
      const response = await fetch(ACCOUNT, {
        credentials: 'include',
        signal: AbortSignal.timeout(2000),
        ...options,
      });
      return response.ok ? known((await response.json()).language) : null;
    } catch {
      return null;
    }
  }

  function browserLanguage() {
    for (const tag of navigator.languages) {
      const language = known(tag.toLowerCase().split('-')[0]);
      if (language) return language;
    }
    return 'en';
  }

  async function resolve() {
    const local = stored();
    if (!local) return browserLanguage();
    // A click on the selector wins over an account value that may not be saved yet.
    if (attempt(() => sessionStorage.getItem(JUST_CHOSEN))) return local;
    const saved = await account();
    // The visitor may have used the selector while the account was loading.
    if (attempt(() => sessionStorage.getItem(JUST_CHOSEN))) return stored() ?? local;
    if (saved) store(saved);
    return saved ?? local;
  }

  function choose(/** @type {string} */ language) {
    store(language);
    attempt(() => sessionStorage.setItem(JUST_CHOSEN, '1'));
    void account({
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ language }),
      keepalive: true,
    });
  }

  document.querySelectorAll('.languages a').forEach((/** @type {HTMLAnchorElement} */ link) => {
    // Mark the English link, so / knows it was chosen however the link is opened.
    if (link.hreflang === 'en') link.search = '?lang=en';
    link.addEventListener('click', () => {
      if (link.hreflang !== 'en') choose(link.hreflang);
      link.hash = location.hash;
    });
  });

  // Only the bare homepage redirects. /nl/ and /de/ are explicit choices.
  if (location.pathname === '/') {
    const url = new URL(location.href);
    if (url.searchParams.get('lang') === 'en') {
      choose('en');
      url.searchParams.delete('lang');
      history.replaceState(null, '', url);
    }
    void resolve().then((language) => {
      if (language !== 'en') location.replace(`/${language}/${location.search}${location.hash}`);
    });
  }
})();
