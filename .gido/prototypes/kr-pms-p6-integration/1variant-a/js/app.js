/* app.js — 철도공단 PMS 통합 플랫폼 라우팅 & 초기화 */
'use strict';

/* =====================================================
 * SPA 라우팅 — 화면 전환
 * ===================================================== */
const screenInitMap = {
  'scr-001': initDashboard,
  'scr-002': initGiseongTable,
  'scr-003': initGiseongForm,
  'scr-004': initDesignChangeTable,
  'scr-005': initDocumentTable,
  'scr-008': initProcessManagement,
  'scr-009': initHolidayWork,
  'scr-010': initContractTable,
  'scr-011': initSubcontractTable,
  'scr-017': initAccountTable
};

const initializedScreens = new Set();

function navigateTo(screenId) {
  // 화면 전환
  $('.screen').removeClass('active');
  const $screen = $('#screen-' + screenId);
  if ($screen.length === 0) {
    console.warn('Screen not found:', screenId);
    return;
  }
  $screen.addClass('active');

  // 사이드바 활성 상태
  $('.sidebar__item, .sidebar__sub-item').removeClass('active');
  $(`[data-nav-item="${screenId}"]`).addClass('active');

  // 페이지 헤더 breadcrumb 업데이트
  const screenName = $(`[data-nav-item="${screenId}"]`).find('.sidebar__label').text() || screenId.toUpperCase();
  const moduleName = $(`[data-nav-item="${screenId}"]`).closest('.sidebar__section').find('.sidebar__section-title').text();
  $('#breadcrumb-module').text(moduleName || '관제');
  $('#breadcrumb-screen').text(screenName);

  // 초기화 (최초 한 번만)
  if (!initializedScreens.has(screenId)) {
    initializedScreens.add(screenId);
    const initFn = screenInitMap[screenId];
    if (typeof initFn === 'function') {
      setTimeout(() => initFn(), 100);
    }
  }

  // URL 해시 업데이트
  window.location.hash = screenId;

  // Tippy 재초기화
  setTimeout(initTooltips, 150);
}

/* =====================================================
 * 사이드바 네비게이션 이벤트
 * ===================================================== */
function initNavigation() {
  $(document).on('click', '[data-nav-item]', function(e) {
    e.preventDefault();
    const screenId = $(this).data('nav-item');
    if (screenId) {
      navigateTo(screenId);
    }
  });

  // 상단 버튼 이벤트
  $(document).on('click', '#btn-guide-tour', function() {
    startGuideTour();
  });

  // 다크모드 토글
  $(document).on('click', '#btn-dark-mode', function() {
    const isDark = document.documentElement.classList.toggle('dark');
    localStorage.setItem('fde-theme', isDark ? 'dark' : 'light');
    Toast.success(isDark ? '다크모드가 활성화되었습니다' : '라이트모드가 활성화되었습니다');
  });

  // 슬라이드오버 닫기
  $(document).on('click', '#btn-slideover-close, #slideover-backdrop', closeSlideover);
  $(document).on('keydown', function(e) {
    if (e.key === 'Escape') closeSlideover();
  });

  // 키보드 단축키 Ctrl+K (검색 포커스)
  $(document).on('keydown', function(e) {
    if (e.ctrlKey && e.key === 'k') {
      e.preventDefault();
      Toast.info('검색 기능 — 준비 중입니다');
    }
  });
}

/* =====================================================
 * 앱 초기화
 * ===================================================== */
$(function() {
  // 컴포넌트 초기화
  Toast.init();
  initSidebar();
  initAlarmBar();
  initNavigation();
  initDropdowns();
  initInlineTabs();
  initTooltips();

  // 해시 기반 초기 화면
  const hash = window.location.hash.replace('#', '');
  const startScreen = hash || 'scr-001';
  navigateTo(startScreen);

  // 해시 변경 감지
  window.addEventListener('hashchange', function() {
    const newHash = window.location.hash.replace('#', '');
    if (newHash && newHash !== $('.screen.active').attr('id')?.replace('screen-', '')) {
      navigateTo(newHash);
    }
  });

  // 사업 선택기 변경
  $(document).on('change', '#project-select', function() {
    const proj = AppData.projects.find(p => p.id === $(this).val());
    if (proj) {
      Toast.info(`사업 변경: ${proj.name}`);
    }
  });

  // 필터바 변경 시 토스트
  $(document).on('change', '.filter-bar select', function() {
    const val = $(this).val();
    if (val) {
      const $count = $(this).closest('.filter-bar').find('.filter-bar__active-count');
      const current = parseInt($count.text()) || 0;
      $count.text(current + 1).removeClass('hidden');
    }
  });

  // 필터 초기화
  $(document).on('click', '.btn-filter-clear', function() {
    $(this).closest('.filter-bar').find('select').val('');
    $(this).closest('.filter-bar').find('.filter-bar__active-count').text('0');
    Toast.info('필터가 초기화되었습니다');
  });

  // 엑셀 다운로드 버튼
  $(document).on('click', '.btn-excel-download', function() {
    Toast.success('엑셀 파일을 다운로드합니다');
  });

  // 인쇄 버튼
  $(document).on('click', '.btn-print', function() {
    window.print();
  });

  console.log('[PMS] 철도공단 PMS 통합 플랫폼 초기화 완료');
});
