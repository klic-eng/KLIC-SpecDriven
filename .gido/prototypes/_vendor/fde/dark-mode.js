/* FDE Framework - Dark Mode Toggle Button
   Inserts toggle button into header. Saves preference to localStorage.
   NOTE: Initial theme application is handled by inline <script> in <head> (FOUC prevention).
   This script only handles the toggle button UI. */
(function() {
  var STORAGE_KEY = 'fde-theme';

  document.addEventListener('DOMContentLoaded', function() {
    var isDark = document.documentElement.getAttribute('data-theme') === 'dark';

    var btn = document.createElement('button');
    btn.className = 'theme-toggle';
    btn.setAttribute('type', 'button');
    btn.setAttribute('aria-label', isDark ? '라이트 모드로 전환' : '다크 모드로 전환');
    btn.innerHTML = '<i class="ri-moon-line theme-toggle__icon--light"></i>' +
                    '<i class="ri-sun-line theme-toggle__icon--dark"></i>';

    btn.addEventListener('click', function() {
      var isDark = document.documentElement.getAttribute('data-theme') === 'dark';
      if (isDark) {
        document.documentElement.removeAttribute('data-theme');
        localStorage.removeItem(STORAGE_KEY);
      } else {
        document.documentElement.setAttribute('data-theme', 'dark');
        localStorage.setItem(STORAGE_KEY, 'dark');
      }
      btn.setAttribute('aria-label', isDark ? '다크 모드로 전환' : '라이트 모드로 전환');
    });

    var header = document.querySelector('.topbar__actions, .topbar, .app-header, header');
    if (header) {
      header.appendChild(btn);
    } else {
      var pos = document.body.getAttribute('data-toggle-position') || 'top:16px;right:16px';
      btn.style.cssText = 'position:fixed;' + pos + ';z-index:900;background:var(--color-surface-elevated);box-shadow:var(--shadow-md);border-radius:var(--radius-full);width:40px;height:40px;';
      document.body.appendChild(btn);
    }
  });
})();
