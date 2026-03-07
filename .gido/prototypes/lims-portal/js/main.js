/* ========================================
   LIMS Portal - Main JavaScript
   Sidebar & Navigation
   ======================================== */

document.addEventListener('DOMContentLoaded', function() {
  initSidebar();
  initNavigation();
  initDropdowns();
  initTabs();
  initModals();
  initAnimations();
});

/* ========================================
   Sidebar Toggle
   ======================================== */
function initSidebar() {
  const sidebar = document.querySelector('.sidebar');
  const toggleBtn = document.querySelector('.sidebar-toggle');

  if (toggleBtn && sidebar) {
    toggleBtn.addEventListener('click', function() {
      sidebar.classList.toggle('collapsed');

      // Save state to localStorage
      localStorage.setItem('sidebarCollapsed', sidebar.classList.contains('collapsed'));
    });

    // Restore sidebar state
    const isCollapsed = localStorage.getItem('sidebarCollapsed') === 'true';
    if (isCollapsed) {
      sidebar.classList.add('collapsed');
    }
  }

  // Mobile sidebar
  const mobileToggle = document.querySelector('.mobile-menu-toggle');
  if (mobileToggle && sidebar) {
    mobileToggle.addEventListener('click', function() {
      sidebar.classList.toggle('open');
    });
  }
}

/* ========================================
   Navigation Active State
   ======================================== */
function initNavigation() {
  const currentPage = window.location.pathname.split('/').pop() || 'index.html';
  const menuItems = document.querySelectorAll('.sidebar-menu li a');

  menuItems.forEach(item => {
    const href = item.getAttribute('href');
    if (href === currentPage) {
      item.parentElement.classList.add('active');
    } else {
      item.parentElement.classList.remove('active');
    }
  });
}

/* ========================================
   Dropdowns
   ======================================== */
function initDropdowns() {
  const dropdowns = document.querySelectorAll('.dropdown');

  dropdowns.forEach(dropdown => {
    const toggle = dropdown.querySelector('.dropdown-toggle');

    if (toggle) {
      toggle.addEventListener('click', function(e) {
        e.stopPropagation();

        // Close other dropdowns
        dropdowns.forEach(d => {
          if (d !== dropdown) {
            d.classList.remove('active');
          }
        });

        dropdown.classList.toggle('active');
      });
    }
  });

  // Close dropdowns when clicking outside
  document.addEventListener('click', function() {
    dropdowns.forEach(dropdown => {
      dropdown.classList.remove('active');
    });
  });
}

/* ========================================
   Tabs
   ======================================== */
function initTabs() {
  const tabContainers = document.querySelectorAll('.tabs-container');

  tabContainers.forEach(container => {
    const tabs = container.querySelectorAll('.tab-item');
    const contents = container.querySelectorAll('.tab-content');

    tabs.forEach(tab => {
      tab.addEventListener('click', function() {
        const target = this.dataset.tab;

        // Update tab states
        tabs.forEach(t => t.classList.remove('active'));
        this.classList.add('active');

        // Update content states
        contents.forEach(content => {
          content.classList.remove('active');
          if (content.id === target) {
            content.classList.add('active');
          }
        });
      });
    });
  });
}

/* ========================================
   Modals
   ======================================== */
function initModals() {
  const modalTriggers = document.querySelectorAll('[data-modal]');
  const modalCloses = document.querySelectorAll('.modal-close, .modal-cancel');

  modalTriggers.forEach(trigger => {
    trigger.addEventListener('click', function() {
      const modalId = this.dataset.modal;
      const overlay = document.getElementById(modalId);

      if (overlay) {
        overlay.classList.add('active');
        document.body.style.overflow = 'hidden';
      }
    });
  });

  modalCloses.forEach(close => {
    close.addEventListener('click', function() {
      const overlay = this.closest('.modal-overlay');

      if (overlay) {
        overlay.classList.remove('active');
        document.body.style.overflow = '';
      }
    });
  });

  // Close on overlay click
  const overlays = document.querySelectorAll('.modal-overlay');
  overlays.forEach(overlay => {
    overlay.addEventListener('click', function(e) {
      if (e.target === overlay) {
        overlay.classList.remove('active');
        document.body.style.overflow = '';
      }
    });
  });

  // Close on Escape key
  document.addEventListener('keydown', function(e) {
    if (e.key === 'Escape') {
      overlays.forEach(overlay => {
        overlay.classList.remove('active');
      });
      document.body.style.overflow = '';
    }
  });
}

/* ========================================
   Toast Notifications
   ======================================== */
function showToast(message, type = 'info') {
  let container = document.querySelector('.toast-container');

  if (!container) {
    container = document.createElement('div');
    container.className = 'toast-container';
    document.body.appendChild(container);
  }

  const toast = document.createElement('div');
  toast.className = `toast ${type}`;

  const icons = {
    success: 'ri-checkbox-circle-fill',
    error: 'ri-close-circle-fill',
    warning: 'ri-error-warning-fill',
    info: 'ri-information-fill'
  };

  toast.innerHTML = `
    <i class="${icons[type] || icons.info}"></i>
    <span>${message}</span>
    <button class="toast-close" onclick="this.parentElement.remove()">
      <i class="ri-close-line"></i>
    </button>
  `;

  container.appendChild(toast);

  // Auto remove after 3 seconds
  setTimeout(() => {
    toast.style.animation = 'slideOut 0.3s ease forwards';
    setTimeout(() => toast.remove(), 300);
  }, 3000);
}

/* ========================================
   KPI Counter Animation
   ======================================== */
function initAnimations() {
  const counters = document.querySelectorAll('.kpi-value[data-count]');

  const observerOptions = {
    threshold: 0.5
  };

  const observer = new IntersectionObserver((entries) => {
    entries.forEach(entry => {
      if (entry.isIntersecting) {
        animateCounter(entry.target);
        observer.unobserve(entry.target);
      }
    });
  }, observerOptions);

  counters.forEach(counter => observer.observe(counter));
}

function animateCounter(element) {
  const target = parseInt(element.dataset.count);
  const duration = 1000;
  const start = 0;
  const startTime = performance.now();

  function update(currentTime) {
    const elapsed = currentTime - startTime;
    const progress = Math.min(elapsed / duration, 1);

    // Easing function
    const easeOutQuart = 1 - Math.pow(1 - progress, 4);
    const current = Math.floor(easeOutQuart * (target - start) + start);

    element.textContent = current.toLocaleString();

    if (progress < 1) {
      requestAnimationFrame(update);
    } else {
      element.textContent = target.toLocaleString();
    }
  }

  requestAnimationFrame(update);
}

/* ========================================
   Table Row Actions
   ======================================== */
function handleTableAction(action, rowId) {
  switch(action) {
    case 'view':
      console.log('View:', rowId);
      break;
    case 'edit':
      console.log('Edit:', rowId);
      break;
    case 'delete':
      if (confirm('정말 삭제하시겠습니까?')) {
        console.log('Delete:', rowId);
        showToast('삭제되었습니다.', 'success');
      }
      break;
  }
}

/* ========================================
   Search & Filter
   ======================================== */
function handleSearch(input) {
  const searchTerm = input.value.toLowerCase();
  const table = input.closest('.card').querySelector('table tbody');

  if (table) {
    const rows = table.querySelectorAll('tr');

    rows.forEach(row => {
      const text = row.textContent.toLowerCase();
      row.style.display = text.includes(searchTerm) ? '' : 'none';
    });
  }
}

function handleFilter(select) {
  const filterValue = select.value;
  const table = select.closest('.card').querySelector('table tbody');

  if (table) {
    const rows = table.querySelectorAll('tr');

    rows.forEach(row => {
      if (filterValue === 'all') {
        row.style.display = '';
      } else {
        const status = row.dataset.status;
        row.style.display = status === filterValue ? '' : 'none';
      }
    });
  }
}

/* ========================================
   Equipment Status Simulation
   ======================================== */
function simulateEquipmentStatus() {
  const progressBars = document.querySelectorAll('.equipment-progress-bar');

  progressBars.forEach(bar => {
    const currentWidth = parseInt(bar.style.width);
    const newWidth = Math.min(currentWidth + Math.random() * 5, 100);
    bar.style.width = newWidth + '%';

    // Update time remaining
    const timeElement = bar.closest('.equipment-card').querySelector('.equipment-meta');
    if (timeElement && newWidth < 100) {
      const remaining = Math.ceil((100 - newWidth) / 5);
      timeElement.textContent = `예상 소요 시간: ${remaining}분`;
    }
  });
}

// Simulate equipment updates every 5 seconds
setInterval(simulateEquipmentStatus, 5000);
