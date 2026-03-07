/* app.js - 라우팅, 화면 전환, 초기화 */

/* =============================================
   앱 상태
   ============================================= */

let currentPage = 'home';
let currentRole = 'teacher';

/* =============================================
   내비게이션 (SPA 라우팅)
   ============================================= */

function navigateTo(page) {
  // 이전 페이지 비활성화
  $('.page-section').removeClass('is-active');
  $('.sidebar-item').removeClass('is-active');

  // 새 페이지 활성화
  $(`[data-page-id="${page}"]`).addClass('is-active');
  $(`.sidebar-item[data-page="${page}"]`).addClass('is-active');

  currentPage = page;

  // 로딩 프로그레스 바
  showProgressBar();

  // 페이지별 초기화
  setTimeout(() => {
    initPage(page);
    hideProgressBar();

    // 스크롤 상단으로
    window.scrollTo({ top: 0, behavior: 'smooth' });
  }, 200);
}

function initPage(page) {
  switch (page) {
    case 'home':
      initHome();
      break;
    case 'tour-apply':
      initTourApply();
      break;
    case 'tour-status':
      initTourStatus();
      break;
    case 'inst-list':
      initInstList();
      break;
    case 'inst-form':
      initInstForm();
      break;
    case 'field-pool':
      initFieldPool();
      break;
    case 'field-board':
      initFieldBoard();
      break;
    case 'rent-apply':
      initRentApply();
      break;
    case 'rent-status':
      initRentStatus();
      break;
    case 'care-reserve':
      initCareReserve();
      break;
    case 'admin-dash':
      initAdminDash();
      break;
    case 'admin-settings':
      initAdminSettings();
      break;
  }
}

/* =============================================
   프로그레스 바
   ============================================= */

function showProgressBar() {
  const $bar = $('#progress-bar-fill');
  $bar.css('width', '0%');
  $bar.animate({ width: '80%' }, 150);
}

function hideProgressBar() {
  const $bar = $('#progress-bar-fill');
  $bar.animate({ width: '100%' }, 100, () => {
    setTimeout(() => $bar.css('width', '0%'), 200);
  });
}

/* =============================================
   역할 전환
   ============================================= */

function switchRole(role) {
  currentRole = role;
  MOCK.currentUser.role = role;

  const roleInfo = MOCK.roles[role];

  // 헤더 업데이트
  $('#header-role-badge').attr('class', `role-badge ${roleInfo.badge}`)
    .html(`<i class="${roleInfo.icon}"></i>${roleInfo.label}`);
  $('#role-switcher-label').text(roleInfo.label);
  $('#header-user-name').text(
    role === 'admin' ? '이관리자' :
    role === 'instructor' ? '박지민' :
    role === 'parent' ? '김학부모' : MOCK.currentUser.name
  );

  // 사이드바 재렌더
  renderSidebar(role);

  // 홈으로 이동 (역할별 메뉴 반영)
  navigateTo('home');

  // Notyf 알림
  showSuccess(`${roleInfo.label} 역할로 전환되었습니다.`);
}

/* =============================================
   홈 (SCR-HOME) 초기화
   ============================================= */

function initHome() {
  // 환영 메시지
  const user = MOCK.currentUser;
  const roleInfo = MOCK.roles[user.role];
  const today = dayjs().format('YYYY년 M월 D일 dddd');

  $('#home-greeting').html(`
    안녕하세요, <strong>${user.name}</strong>${roleInfo.label === '교직원' ? ' 선생님' : ''}!
  `);
  $('#home-date').text(today);
  $('#home-school').text(
    user.role === 'instructor' ? '강사 포털 접속 중' :
    user.role === 'parent'     ? '학부모 포털 접속 중' :
    user.role === 'admin'      ? '관리자 포털 접속 중' :
    user.school
  );

  // 공지사항
  renderNoticeList(MOCK.notices.slice(0, 5), '#home-notices');

  // 내 신청 현황 카드
  const cardHtml = MOCK.myApplications.map(app => `
    <div class="my-status-card my-status-card--${app.type}" data-page="${
      app.type === 'tour' ? 'tour-status' :
      app.type === 'rent' ? 'rent-status' :
      app.type === 'care' ? 'care-reserve' : 'field-pool'
    }" role="button" tabindex="0">
      <div class="my-status-card__icon">${
        app.type === 'tour' ? '🚌' :
        app.type === 'rent' ? '🎻' :
        app.type === 'care' ? '🏫' : '🏕️'
      }</div>
      <div class="my-status-card__info">
        <div class="my-status-card__title">${app.label}</div>
        <div class="my-status-card__detail">${app.id} · ${app.date}</div>
      </div>
      ${renderStatusBadge(app.status, app.statusLabel)}
    </div>
  `).join('');
  $('#home-my-status').html(cardHtml);

  // 빠른 바로가기
  renderQuickLinks(user.role, '#home-quicklinks');

  // 내 신청 현황 카드 클릭 → 페이지 이동 (중복 방지: off 후 재등록)
  $(document).off('click', '#home-my-status .my-status-card')
    .on('click', '#home-my-status .my-status-card', function() {
      const page = $(this).attr('data-page');
      navigateTo(page);
    });
}

/* =============================================
   이벤트 위임 등록
   ============================================= */

function registerGlobalEvents() {
  // 사이드바 메뉴 클릭
  $(document).on('click', '.sidebar-item[data-page]', function() {
    navigateTo($(this).attr('data-page'));
  });

  // 퀵링크 클릭
  $(document).on('click', '.quicklink-item[data-page]', function() {
    navigateTo($(this).attr('data-page'));
  });

  // 공지사항 클릭 → 모달
  $(document).on('click', '#home-notices .notice-item', function() {
    const id = $(this).attr('data-id');
    const notice = MOCK.notices.find(n => n.id == id);
    if (notice) showNoticeModal(notice);
  });

  // 역할 전환 드롭다운
  $(document).on('click', '#role-switcher-btn', function(e) {
    e.stopPropagation();
    $('#role-dropdown').toggleClass('is-open');
  });

  $(document).on('click', '.role-dropdown-item', function() {
    const role = $(this).attr('data-role');
    $('#role-dropdown').removeClass('is-open');
    switchRole(role);
  });

  // 드롭다운 외부 클릭 닫기
  $(document).on('click', function() {
    $('#role-dropdown').removeClass('is-open');
  });

  // 모바일 메뉴 토글
  $(document).on('click', '#mobile-menu-btn', function() {
    $('.app-sidebar').toggleClass('is-open');
    $('.sidebar-overlay').toggleClass('is-visible');
  });

  $(document).on('click', '.sidebar-overlay', function() {
    $('.app-sidebar').removeClass('is-open');
    $('.sidebar-overlay').removeClass('is-visible');
  });

  // 키보드 접근성 - Enter/Space로 클릭
  $(document).on('keydown', '[role="button"][tabindex="0"]', function(e) {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      $(this).trigger('click');
    }
  });

  // Esc 키 - 드롭다운 닫기
  $(document).on('keydown', function(e) {
    if (e.key === 'Escape') {
      $('#role-dropdown').removeClass('is-open');
      $('.app-sidebar').removeClass('is-open');
      $('.sidebar-overlay').removeClass('is-visible');
    }
  });

  // 가이드 투어 버튼
  $(document).on('click', '#btn-guide-tour', function() {
    startTour();
  });

  // Ctrl+K 검색바 포커스
  $(document).on('keydown', function(e) {
    if (e.ctrlKey && e.key === 'k') {
      e.preventDefault();
      $('#header-search').focus();
    }
  });
}

/* =============================================
   앱 초기화
   ============================================= */

$(document).ready(function() {
  // 라이브러리 초기화
  initNotyf();
  initTabPanel('.tab-panel');
  initCollapsible();
  initTippy();
  initChatbot();

  // Day.js 한국어 설정
  if (window.dayjs && dayjs.locale) {
    dayjs.locale('ko');
  }

  // 역할 초기화
  currentRole = MOCK.currentUser.role;
  renderSidebar(currentRole);
  $('#header-role-badge').attr('class', `role-badge ${MOCK.roles[currentRole].badge}`)
    .html(`<i class="${MOCK.roles[currentRole].icon}"></i>${MOCK.roles[currentRole].label}`);
  $('#header-user-name').text(MOCK.currentUser.name);
  $('#header-avatar-initial').text(MOCK.currentUser.avatarInitial);

  // 전역 이벤트 등록
  registerGlobalEvents();

  // 첫 화면: 홈
  navigateTo('home');
});
