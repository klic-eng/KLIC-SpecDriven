/**
 * 부산 교육청 학부모 앱 - Main JavaScript
 * 인터랙션 및 동적 기능
 */

// === DOM Ready ===
document.addEventListener('DOMContentLoaded', () => {
  initTabBar();
  initTabs();
  initLanguageTabs();
  initToggleSwitches();
  initModals();
  initDropdowns();
  initSwiper();
  initNotifications();
  initSearchFilter();
  initAdminSidebar();
});

// === Tab Bar Navigation ===
function initTabBar() {
  const tabItems = document.querySelectorAll('.tab-item');

  tabItems.forEach(item => {
    item.addEventListener('click', () => {
      // 이미 활성화된 탭이면 무시
      if (item.classList.contains('active')) return;

      // 활성화 상태 변경
      document.querySelectorAll('.tab-item').forEach(t => t.classList.remove('active'));
      item.classList.add('active');

      // 실제 페이지 이동은 href로 처리
    });
  });
}

// === Content Tabs ===
function initTabs() {
  const tabs = document.querySelectorAll('.tab');
  const tabContents = document.querySelectorAll('.tab-content');

  tabs.forEach(tab => {
    tab.addEventListener('click', () => {
      const targetId = tab.dataset.tab;

      // 모든 탭 비활성화
      tabs.forEach(t => t.classList.remove('active'));
      tabContents.forEach(c => c.classList.remove('active'));

      // 선택된 탭 활성화
      tab.classList.add('active');
      document.getElementById(targetId)?.classList.add('active');
    });
  });
}

// === Language Tabs ===
function initLanguageTabs() {
  const langTabs = document.querySelectorAll('.lang-tab');
  const langContents = document.querySelectorAll('.lang-content');

  langTabs.forEach(tab => {
    tab.addEventListener('click', () => {
      const targetLang = tab.dataset.lang;

      // 모든 탭 비활성화
      langTabs.forEach(t => t.classList.remove('active'));
      langContents.forEach(c => c.classList.remove('active'));

      // 선택된 탭 활성화
      tab.classList.add('active');
      document.getElementById(`lang-${targetLang}`)?.classList.add('active');
    });
  });
}

// === Toggle Switches ===
function initToggleSwitches() {
  const toggles = document.querySelectorAll('.toggle-switch input');

  toggles.forEach(toggle => {
    toggle.addEventListener('change', (e) => {
      const label = e.target.closest('.toggle-switch').querySelector('.toggle-label');
      const status = e.target.checked ? 'ON' : 'OFF';

      // 토스트 알림
      if (label) {
        showToast(`${label.textContent} 알림이 ${status}되었습니다.`, 'success');
      }

      // API 호출 예정 (실제 구현 시)
      console.log('Toggle changed:', e.target.name, e.target.checked);
    });
  });
}

// === Modals ===
function initModals() {
  // 모달 열기
  document.querySelectorAll('[data-modal-target]').forEach(trigger => {
    trigger.addEventListener('click', () => {
      const modalId = trigger.dataset.modalTarget;
      openModal(modalId);
    });
  });

  // 모달 닫기 (배경 클릭)
  document.querySelectorAll('.modal-backdrop').forEach(backdrop => {
    backdrop.addEventListener('click', (e) => {
      if (e.target === backdrop) {
        closeModal(backdrop.id);
      }
    });
  });

  // 모달 닫기 버튼
  document.querySelectorAll('.modal-close').forEach(btn => {
    btn.addEventListener('click', () => {
      const modal = btn.closest('.modal-backdrop');
      if (modal) {
        closeModal(modal.id);
      }
    });
  });
}

function openModal(modalId) {
  const modal = document.getElementById(modalId);
  if (modal) {
    modal.classList.add('active');
    document.body.style.overflow = 'hidden';
  }
}

function closeModal(modalId) {
  const modal = document.getElementById(modalId);
  if (modal) {
    modal.classList.remove('active');
    document.body.style.overflow = '';
  }
}

// 전역 함수로 노출
window.openModal = openModal;
window.closeModal = closeModal;

// === Dropdowns ===
function initDropdowns() {
  document.querySelectorAll('.dropdown-trigger').forEach(trigger => {
    trigger.addEventListener('click', (e) => {
      e.stopPropagation();
      const dropdown = trigger.closest('.dropdown');
      dropdown.classList.toggle('active');
    });
  });

  // 외부 클릭 시 닫기
  document.addEventListener('click', () => {
    document.querySelectorAll('.dropdown.active').forEach(d => {
      d.classList.remove('active');
    });
  });
}

// === Swiper (Children Cards) ===
function initSwiper() {
  const swiperContainer = document.querySelector('.swiper-container');
  if (!swiperContainer) return;

  const wrapper = swiperContainer.querySelector('.swiper-wrapper');
  const slides = wrapper.querySelectorAll('.swiper-slide');
  const dotsContainer = swiperContainer.querySelector('.swiper-dots');

  let currentIndex = 0;
  let startX = 0;
  let isDragging = false;

  // Dots 생성
  slides.forEach((_, index) => {
    const dot = document.createElement('button');
    dot.className = `swiper-dot ${index === 0 ? 'active' : ''}`;
    dot.addEventListener('click', () => goToSlide(index));
    dotsContainer.appendChild(dot);
  });

  const dots = dotsContainer.querySelectorAll('.swiper-dot');

  function goToSlide(index) {
    currentIndex = index;
    const offset = -index * 100;
    wrapper.style.transform = `translateX(${offset}%)`;

    dots.forEach((dot, i) => {
      dot.classList.toggle('active', i === index);
    });
  }

  // Touch Events
  wrapper.addEventListener('touchstart', (e) => {
    startX = e.touches[0].clientX;
    isDragging = true;
    wrapper.style.transition = 'none';
  });

  wrapper.addEventListener('touchmove', (e) => {
    if (!isDragging) return;

    const currentX = e.touches[0].clientX;
    const diff = currentX - startX;
    const offset = -currentIndex * 100 + (diff / swiperContainer.offsetWidth) * 100;
    wrapper.style.transform = `translateX(${offset}%)`;
  });

  wrapper.addEventListener('touchend', (e) => {
    if (!isDragging) return;
    isDragging = false;
    wrapper.style.transition = 'transform 0.3s ease';

    const endX = e.changedTouches[0].clientX;
    const diff = endX - startX;

    if (diff < -50 && currentIndex < slides.length - 1) {
      goToSlide(currentIndex + 1);
    } else if (diff > 50 && currentIndex > 0) {
      goToSlide(currentIndex - 1);
    } else {
      goToSlide(currentIndex);
    }
  });

  // 전역 함수로 노출
  window.swiperGoTo = goToSlide;
}

// === Notifications ===
function initNotifications() {
  const notificationBtn = document.querySelector('.notification-trigger');

  if (notificationBtn) {
    notificationBtn.addEventListener('click', () => {
      showToast('새로운 알림이 없습니다.', 'info');
    });
  }
}

// === Toast Notifications ===
function showToast(message, type = 'info') {
  const container = document.querySelector('.toast-container') || createToastContainer();

  const toast = document.createElement('div');
  toast.className = `toast toast-${type}`;
  toast.textContent = message;

  container.appendChild(toast);

  setTimeout(() => {
    toast.style.animation = 'slideUp 0.3s ease reverse';
    setTimeout(() => toast.remove(), 300);
  }, 3000);
}

function createToastContainer() {
  const container = document.createElement('div');
  container.className = 'toast-container';
  document.body.appendChild(container);
  return container;
}

// 전역 함수로 노출
window.showToast = showToast;

// === Search & Filter ===
function initSearchFilter() {
  const searchInput = document.querySelector('.search-bar input');

  if (searchInput) {
    let debounceTimer;

    searchInput.addEventListener('input', (e) => {
      clearTimeout(debounceTimer);
      debounceTimer = setTimeout(() => {
        const query = e.target.value.toLowerCase();
        filterList(query);
      }, 300);
    });
  }

  // Filter Chips
  document.querySelectorAll('.filter-chip').forEach(chip => {
    chip.addEventListener('click', () => {
      chip.classList.toggle('active');
      applyFilters();
    });
  });
}

function filterList(query) {
  const items = document.querySelectorAll('[data-searchable]');

  items.forEach(item => {
    const text = item.textContent.toLowerCase();
    const shouldShow = text.includes(query);
    item.style.display = shouldShow ? '' : 'none';
  });
}

function applyFilters() {
  const activeFilters = Array.from(document.querySelectorAll('.filter-chip.active'))
    .map(chip => chip.dataset.filter);

  const items = document.querySelectorAll('[data-filterable]');

  items.forEach(item => {
    const itemFilters = item.dataset.filters?.split(',') || [];
    const shouldShow = activeFilters.length === 0 ||
                       activeFilters.some(f => itemFilters.includes(f));
    item.style.display = shouldShow ? '' : 'none';
  });
}

// === Admin Sidebar ===
function initAdminSidebar() {
  const menuToggle = document.querySelector('.menu-toggle');
  const sidebar = document.querySelector('.admin-sidebar');
  const overlay = document.querySelector('.sidebar-overlay');

  if (menuToggle && sidebar) {
    menuToggle.addEventListener('click', () => {
      sidebar.classList.toggle('active');
      if (overlay) {
        overlay.classList.toggle('active');
      }
    });

    if (overlay) {
      overlay.addEventListener('click', () => {
        sidebar.classList.remove('active');
        overlay.classList.remove('active');
      });
    }
  }
}

// === Form Validation ===
function validateForm(formId) {
  const form = document.getElementById(formId);
  if (!form) return false;

  let isValid = true;
  const requiredFields = form.querySelectorAll('[required]');

  requiredFields.forEach(field => {
    if (!field.value.trim()) {
      isValid = false;
      showFieldError(field, '필수 항목입니다.');
    } else {
      clearFieldError(field);
    }
  });

  return isValid;
}

function showFieldError(field, message) {
  field.classList.add('error');

  let errorEl = field.parentNode.querySelector('.form-error');
  if (!errorEl) {
    errorEl = document.createElement('div');
    errorEl.className = 'form-error';
    field.parentNode.appendChild(errorEl);
  }
  errorEl.textContent = message;
}

function clearFieldError(field) {
  field.classList.remove('error');
  const errorEl = field.parentNode.querySelector('.form-error');
  if (errorEl) {
    errorEl.remove();
  }
}

// 전역 함수로 노출
window.validateForm = validateForm;

// === Approval Actions ===
function approveParent(parentId) {
  if (confirm('이 학부모의 연결을 승인하시겠습니까?')) {
    showToast('승인이 완료되었습니다.', 'success');
    // API 호출 예정
    console.log('Approved:', parentId);

    // UI 업데이트
    const row = document.querySelector(`[data-parent-id="${parentId}"]`);
    if (row) {
      row.querySelector('.status-badge').className = 'badge-status badge-approved';
      row.querySelector('.status-badge').textContent = '승인완료';
      row.querySelector('.action-buttons').innerHTML = '';
    }
  }
}

function rejectParent(parentId) {
  if (confirm('이 학부모의 연결을 거부하시겠습니까?')) {
    showToast('거부 처리되었습니다.', 'warning');
    // API 호출 예정
    console.log('Rejected:', parentId);

    // UI 업데이트
    const row = document.querySelector(`[data-parent-id="${parentId}"]`);
    if (row) {
      row.querySelector('.status-badge').className = 'badge-status badge-rejected';
      row.querySelector('.status-badge').textContent = '거부됨';
      row.querySelector('.action-buttons').innerHTML = '';
    }
  }
}

// 전역 함수로 노출
window.approveParent = approveParent;
window.rejectParent = rejectParent;

// === Push Notification Send ===
function sendPushNotification() {
  const title = document.getElementById('push-title')?.value;
  const content = document.getElementById('push-content')?.value;
  const target = document.querySelector('input[name="push-target"]:checked')?.value;

  if (!title || !content) {
    showToast('제목과 내용을 입력해주세요.', 'error');
    return;
  }

  showToast('푸시 알림이 발송되었습니다.', 'success');
  console.log('Push sent:', { title, content, target });

  // 폼 초기화
  document.getElementById('push-title').value = '';
  document.getElementById('push-content').value = '';
}

// 전역 함수로 노출
window.sendPushNotification = sendPushNotification;

// === Child Management ===
function addChild() {
  const studentId = document.getElementById('child-student-id')?.value;
  const studentName = document.getElementById('child-name')?.value;
  const school = document.getElementById('child-school')?.value;
  const grade = document.getElementById('child-grade')?.value;

  if (!studentId || !studentName || !school || !grade) {
    showToast('모든 항목을 입력해주세요.', 'error');
    return;
  }

  showToast('자녀 등록 신청이 완료되었습니다. 승인을 기다려주세요.', 'success');
  console.log('Child added:', { studentId, studentName, school, grade });

  closeModal('modal-add-child');
}

function removeChild(childId) {
  if (confirm('자녀 연결을 해제하시겠습니까?')) {
    showToast('자녀 연결이 해제되었습니다.', 'success');
    console.log('Child removed:', childId);

    // UI 업데이트
    const card = document.querySelector(`[data-child-id="${childId}"]`);
    if (card) {
      card.remove();
    }
  }
}

// 전역 함수로 노출
window.addChild = addChild;
window.removeChild = removeChild;

// === Utility Functions ===
function formatDate(dateString) {
  const date = new Date(dateString);
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const day = String(date.getDate()).padStart(2, '0');
  return `${year}.${month}.${day}`;
}

function formatTime(dateString) {
  const date = new Date(dateString);
  const hours = String(date.getHours()).padStart(2, '0');
  const minutes = String(date.getMinutes()).padStart(2, '0');
  return `${hours}:${minutes}`;
}

// 전역 함수로 노출
window.formatDate = formatDate;
window.formatTime = formatTime;

// === Logout ===
function logout() {
  if (confirm('로그아웃 하시겠습니까?')) {
    showToast('로그아웃 되었습니다.', 'info');
    // 실제 구현 시 로그인 페이지로 리다이렉트
    setTimeout(() => {
      window.location.href = 'login.html';
    }, 1000);
  }
}

// 전역 함수로 노출
window.logout = logout;

// === Smooth Scroll ===
document.querySelectorAll('a[href^="#"]').forEach(anchor => {
  anchor.addEventListener('click', function(e) {
    const targetId = this.getAttribute('href');
    if (targetId === '#') return;

    const target = document.querySelector(targetId);
    if (target) {
      e.preventDefault();
      target.scrollIntoView({
        behavior: 'smooth',
        block: 'start'
      });
    }
  });
});
