// API Router - Interactions
// 모든 인터랙션: 클릭, 키보드, 드래그앤드롭, 토글, 마스킹

const Interactions = {

  // 현재 선택된 프로바이더
  selectedProviderId: 'openai',

  // 선택된 규칙 ID
  selectedRuleId: null,

  // 선택된 키 목록 (체크박스)
  selectedKeys: new Set(),

  // 키 reveal 타이머
  revealTimers: {},

  // 경보 상태
  dismissedAlerts: new Set(),

  init() {
    this.initSidebarNav();
    this.initAlerts();
    this.initCommandPalette();
    this.initKeyReveal();
    this.initSwitchToggles();
    this.initBulkActions();
    this.initRuleInteractions();
    this.initConsole();
    this.initComplianceForm();
    this.initModals();
    this.initProviderCards();
    this.initContextMenus();
    this.initSortable();
    this.initChartHoverEffects();
  },

  // === 사이드바 내비게이션 ===
  initSidebarNav() {
    $(document).on('click', '.sidebar__item', function() {
      const page = $(this).data('page');
      if (!page) return;
      App.navigate(page);
    });

    // 키보드 내비게이션
    $(document).on('keydown', '.sidebar__item', function(e) {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        $(this).trigger('click');
      }
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        $(this).next('.sidebar__item').focus();
      }
      if (e.key === 'ArrowUp') {
        e.preventDefault();
        $(this).prev('.sidebar__item').focus();
      }
    });
  },

  // === 경보 해제 ===
  initAlerts() {
    $(document).on('click', '.alert-strip__close', function() {
      const alertId = $(this).closest('.alert-strip').data('alert-id');
      $(this).closest('.alert-strip').slideUp(200, function() { $(this).remove(); });
      Interactions.dismissedAlerts.add(alertId);
    });

    $(document).on('click', '.alert__close', function() {
      $(this).closest('.alert').slideUp(200, function() { $(this).remove(); });
    });
  },

  // === Ctrl+K 커맨드 팔레트 ===
  initCommandPalette() {
    const palette = $('#command-palette');
    const input = palette.find('#palette-input');

    const commands = [
      { icon: 'ri-add-circle-line', label: '새 API 키 추가', shortcut: 'N', action: 'add-key' },
      { icon: 'ri-dashboard-3-line', label: '오버뷰 대시보드', action: 'nav-overview' },
      { icon: 'ri-key-2-line', label: '프로바이더 & 키 관리', action: 'nav-keys' },
      { icon: 'ri-route-line', label: '라우팅 규칙 설정', action: 'nav-routing' },
      { icon: 'ri-terminal-box-line', label: 'API 테스트 콘솔', action: 'nav-console' },
      { icon: 'ri-shield-check-line', label: '보안 & 컴플라이언스', action: 'nav-compliance' },
      { icon: 'ri-refresh-line', label: '전체 새로고침', action: 'refresh' },
      { icon: 'ri-download-line', label: '설정 내보내기 (JSON)', action: 'export' }
    ];

    function renderCommands(list) {
      const html = list.map((cmd, i) => `
        <div class="command-palette__item ${i === 0 ? 'focused' : ''}" data-action="${cmd.action}" tabindex="0">
          <i class="${cmd.icon}"></i>
          <span class="command-palette__item-label">${cmd.label}</span>
          ${cmd.shortcut ? `<span class="command-palette__item-shortcut">${cmd.shortcut}</span>` : ''}
        </div>
      `).join('');
      palette.find('.command-palette__results').html(html);
    }

    function openPalette() {
      palette.addClass('visible');
      input.val('').focus();
      renderCommands(commands);
    }

    function closePalette() {
      palette.removeClass('visible');
    }

    $(document).on('keydown', function(e) {
      if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
        e.preventDefault();
        palette.hasClass('visible') ? closePalette() : openPalette();
      }
      if (e.key === 'Escape') {
        closePalette();
      }
    });

    palette.on('click', function(e) {
      if ($(e.target).is('#command-palette')) closePalette();
    });

    input.on('input', function() {
      const query = $(this).val().toLowerCase();
      const filtered = query
        ? commands.filter(c => c.label.toLowerCase().includes(query))
        : commands;
      renderCommands(filtered);
    });

    $(document).on('click', '.command-palette__item', function() {
      const action = $(this).data('action');
      closePalette();
      Interactions.handlePaletteAction(action);
    });

    // Arrow key navigation in palette
    $(document).on('keydown', '#command-palette', function(e) {
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        const focused = palette.find('.command-palette__item.focused');
        const next = focused.next('.command-palette__item');
        if (next.length) { focused.removeClass('focused'); next.addClass('focused'); }
      }
      if (e.key === 'ArrowUp') {
        e.preventDefault();
        const focused = palette.find('.command-palette__item.focused');
        const prev = focused.prev('.command-palette__item');
        if (prev.length) { focused.removeClass('focused'); prev.addClass('focused'); }
      }
      if (e.key === 'Enter') {
        e.preventDefault();
        palette.find('.command-palette__item.focused').trigger('click');
      }
    });
  },

  handlePaletteAction(action) {
    const navMap = {
      'nav-overview': 'overview',
      'nav-keys': 'keys',
      'nav-routing': 'routing',
      'nav-console': 'console',
      'nav-compliance': 'compliance'
    };
    if (navMap[action]) {
      App.navigate(navMap[action]);
    } else if (action === 'add-key') {
      Components.showAddKeyModal(Interactions.selectedProviderId, (data) => {
        Components.toast('success', `${data.name} 키가 추가되었습니다.`);
      });
    } else if (action === 'refresh') {
      App.refreshCurrentPage();
    } else if (action === 'export') {
      const json = JSON.stringify({ providers: AppData.providers, rules: AppData.routingRules }, null, 2);
      const blob = new Blob([json], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'api-router-config.json';
      a.click();
      Components.toast('success', '설정이 JSON 파일로 내보내기되었습니다.');
    }
  },

  // === 키 마스킹 토글 (3초 후 자동 재마스킹) ===
  initKeyReveal() {
    $(document).on('click', '.key-reveal-btn', function() {
      const keyId = $(this).data('key-id');
      const key = AppData.keys.find(k => k.id === keyId);
      if (!key) return;

      const span = $(`.key-value-masked[data-key-id="${keyId}"]`);
      const btn = $(this);
      const isRevealed = span.data('revealed') === true;

      if (isRevealed) {
        // 재마스킹
        span.text(key.keyMasked).data('revealed', false);
        btn.html('<i class="ri-eye-line"></i> 표시');
        clearTimeout(Interactions.revealTimers[keyId]);
      } else {
        // 평문 표시
        span.text(key.keyValue).data('revealed', true).addClass('key-value-plain').removeClass('key-value-masked');
        btn.html('<i class="ri-eye-off-line"></i> 숨김');

        // 3초 후 자동 재마스킹
        Interactions.revealTimers[keyId] = setTimeout(() => {
          span.text(key.keyMasked).data('revealed', false).removeClass('key-value-plain').addClass('key-value-masked');
          btn.html('<i class="ri-eye-line"></i> 표시');
        }, 3000);
      }
    });
  },

  // === 폼 스위치 토글 ===
  initSwitchToggles() {
    $(document).on('click', '.form-switch:not(.disabled)', function() {
      const keyId = $(this).data('key-id');
      const key = AppData.keys.find(k => k.id === keyId);
      if (!key) return;

      const isActive = key.status === 'active';
      const switchEl = $(this);

      Components.showToggleConfirm(
        key.name,
        isActive,
        () => {
          // 상태 변경
          key.status = isActive ? 'inactive' : 'active';
          switchEl.toggleClass('on', key.status === 'active');
          switchEl.attr('aria-checked', key.status === 'active');

          // 테이블 행 배지 업데이트 (Tabulator 사용 시)
          const action = isActive ? '비활성화' : '활성화';
          Components.toast('success', `${key.name} 키가 ${action}되었습니다.`);

          // 프로바이더 통계 갱신
          App.updateProviderStats();
          if (App.currentPage === 'keys') {
            App.renderKeyTable(Interactions.selectedProviderId);
          }
        },
        () => {
          // 취소: 아무것도 하지 않음 (원위치는 이미 된 상태)
        }
      );
    });

    // 키보드 접근성
    $(document).on('keydown', '.form-switch', function(e) {
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        $(this).trigger('click');
      }
    });
  },

  // === 다중 선택 & 대량 액션 ===
  initBulkActions() {
    $(document).on('change', '#select-all-keys', function() {
      const checked = $(this).prop('checked');
      $('.key-row-checkbox').prop('checked', checked);

      Interactions.selectedKeys.clear();
      if (checked) {
        $('.key-row-checkbox').each(function() {
          Interactions.selectedKeys.add($(this).data('key-id'));
        });
      }
      Interactions.updateBulkBar();
    });

    $(document).on('change', '.key-row-checkbox', function() {
      const keyId = $(this).data('key-id');
      if ($(this).prop('checked')) {
        Interactions.selectedKeys.add(keyId);
      } else {
        Interactions.selectedKeys.delete(keyId);
        $('#select-all-keys').prop('checked', false);
      }
      Interactions.updateBulkBar();
    });

    // 대량 비활성화
    $(document).on('click', '#bulk-deactivate', function() {
      if (Interactions.selectedKeys.size === 0) return;
      Interactions.selectedKeys.forEach(keyId => {
        const key = AppData.keys.find(k => k.id === keyId);
        if (key) key.status = 'inactive';
      });
      Components.toast('success', `${Interactions.selectedKeys.size}개 키가 비활성화되었습니다.`);
      Interactions.selectedKeys.clear();
      Interactions.updateBulkBar();
      App.renderKeyTable(Interactions.selectedProviderId);
    });

    // 대량 삭제
    $(document).on('click', '#bulk-delete', function() {
      const count = Interactions.selectedKeys.size;
      if (count === 0) return;

      const overlay = $('#modal-delete');
      overlay.find('.modal__desc').html(`선택한 <strong>${count}개</strong> 키를 삭제하려면 아래에 <strong>DELETE</strong>를 입력하세요.`);
      overlay.find('#delete-confirm-input').val('').attr('placeholder', 'DELETE');
      overlay.find('#delete-confirm-btn').prop('disabled', true);
      overlay.addClass('visible');

      overlay.find('#delete-confirm-input').off('input').on('input', function() {
        overlay.find('#delete-confirm-btn').prop('disabled', $(this).val().trim() !== 'DELETE');
      });

      overlay.find('#delete-confirm-btn').off('click.bulk').on('click.bulk', function() {
        overlay.removeClass('visible');
        Interactions.selectedKeys.forEach(keyId => {
          const idx = AppData.keys.findIndex(k => k.id === keyId);
          if (idx !== -1) AppData.keys.splice(idx, 1);
        });
        Components.toast('success', `${count}개 키가 삭제되었습니다.`);
        Interactions.selectedKeys.clear();
        Interactions.updateBulkBar();
        App.renderKeyTable(Interactions.selectedProviderId);
      });

      overlay.find('[data-action="close-modal"]').off('click.bulk').on('click.bulk', () => {
        overlay.removeClass('visible');
      });
    });
  },

  updateBulkBar() {
    const bar = $('.bulk-action-bar');
    if (Interactions.selectedKeys.size > 0) {
      bar.addClass('visible');
      bar.find('.bulk-action-bar__count').text(`${Interactions.selectedKeys.size}개 선택됨`);
    } else {
      bar.removeClass('visible');
    }
  },

  // === 라우팅 규칙 인터랙션 ===
  initRuleInteractions() {
    // 규칙 행 클릭 → 서브패널 슬라이드인
    $(document).on('click', '.rule-row', function() {
      const ruleId = $(this).data('rule-id');
      if (Interactions.selectedRuleId === ruleId) {
        // 동일 클릭 시 닫기
        Interactions.selectedRuleId = null;
        $('.rule-row').removeClass('active-rule');
        $('.rule-subpanel').removeClass('visible');
        return;
      }
      Interactions.selectedRuleId = ruleId;
      $('.rule-row').removeClass('active-rule');
      $(this).addClass('active-rule');
      App.renderRuleSubpanel(ruleId);
    });

    // 드래그 핸들 클릭 방지 (SortableJS가 처리)
    $(document).on('click', '.rule-row__handle', function(e) {
      e.stopPropagation();
    });
  },

  // === SortableJS 드래그앤드롭 ===
  initSortable() {
    const rulesListEl = document.getElementById('rules-list');
    if (!rulesListEl || !window.Sortable) return;

    Sortable.create(rulesListEl, {
      animation: 150,
      handle: '.rule-row__handle',
      ghostClass: 'rule-row--ghost',
      chosenClass: 'rule-row--chosen',
      onEnd(evt) {
        const ruleId = evt.item.dataset.ruleId;
        const newIndex = evt.newIndex;

        // 데이터 재정렬 (마지막 기본 규칙 제외)
        const regularRules = AppData.routingRules.filter(r => r.priority !== 99);
        const defaultRule = AppData.routingRules.find(r => r.priority === 99);
        const moved = regularRules.splice(evt.oldIndex, 1)[0];
        regularRules.splice(newIndex, 0, moved);

        // 우선순위 재할당
        regularRules.forEach((r, i) => { r.priority = i + 1; });

        Components.toast('success', '라우팅 규칙 우선순위가 변경되었습니다.');
        App.renderRuleList();
      }
    });
  },

  // === API 테스트 콘솔 ===
  initConsole() {
    $(document).on('click', '#send-request-btn', function() {
      App.sendTestRequest();
    });

    $(document).on('click', '#clear-response-btn', function() {
      $('#response-output').html(`
        <div class="console-output--empty">
          <i class="ri-flask-line"></i>
          <div>요청을 전송하면 응답이 여기에 표시됩니다</div>
        </div>
      `);
      $('#response-headers').empty();
      $('#routing-trace').empty();
      $('#response-status-bar').hide();
    });

    // 탭 전환
    $(document).on('click', '.tab-nav__item', function() {
      const tab = $(this).data('tab');
      $(this).closest('.console-panel').find('.tab-nav__item').removeClass('active');
      $(this).addClass('active');
      $(this).closest('.console-panel').find('.tab-content').hide();
      $(`#tab-${tab}`).show();
    });
  },

  // === 컴플라이언스 폼 ===
  initComplianceForm() {
    // 섹션 접기/펼치기
    $(document).on('click', '.compliance-section__header', function() {
      $(this).closest('.compliance-section').toggleClass('collapsed');
    });

    // IP 추가
    $(document).on('click', '#add-ip-btn', function() {
      const input = $('#new-ip-input');
      const ip = input.val().trim();
      if (!ip) return;

      const item = $(`
        <div class="allowed-ip-item">
          <i class="ri-global-line" style="color:var(--color-text-muted);font-size:14px;"></i>
          <span>${ip}</span>
          <button class="allowed-ip-item__remove" aria-label="IP 삭제" title="삭제">
            <i class="ri-delete-bin-line"></i>
          </button>
        </div>
      `);
      $('#allowed-ip-list').append(item);
      AppData.compliance.ipWhitelist.push(ip);
      input.val('');
    });

    $(document).on('click', '.allowed-ip-item__remove', function() {
      const ip = $(this).prev('span').text();
      const idx = AppData.compliance.ipWhitelist.indexOf(ip);
      if (idx !== -1) AppData.compliance.ipWhitelist.splice(idx, 1);
      $(this).closest('.allowed-ip-item').remove();
    });

    // 컴플라이언스 저장
    $(document).on('click', '#compliance-save-btn-main', function() {
      Components.showComplianceSaveWarning(() => {
        Components.toast('success', '컴플라이언스 정책이 모든 키에 적용되었습니다.');
      });
    });
  },

  // === 모달 ===
  initModals() {
    // 모달 닫기 (오버레이 클릭)
    $(document).on('click', '.modal-overlay', function(e) {
      if ($(e.target).is('.modal-overlay')) {
        $(this).removeClass('visible');
      }
    });

    // ESC 닫기
    $(document).on('keydown', function(e) {
      if (e.key === 'Escape') {
        $('.modal-overlay.visible').removeClass('visible');
        $('#command-palette').removeClass('visible');
        Components.hideContextMenu();
      }
    });
  },

  // === 프로바이더 카드 클릭 ===
  initProviderCards() {
    $(document).on('click', '.card--interactive[data-provider-id]', function() {
      const providerId = $(this).data('provider-id');
      Interactions.selectedProviderId = providerId;
      $('.card--interactive').removeClass('selected');
      $(this).addClass('selected');
      App.renderKeyTable(providerId);
    });

    // KPI 카드 클릭 → keys 화면으로 이동
    $(document).on('click', '.stat-card[data-filter]', function() {
      const filter = $(this).data('filter');
      App.navigate('keys', filter);
    });
  },

  // === 컨텍스트 메뉴 ===
  initContextMenus() {
    // 키 테이블 행 우클릭
    $(document).on('contextmenu', '.tabulator-row', function(e) {
      e.preventDefault();
      const row = $(this);
      const keyId = row.data('key-id');
      const key = AppData.keys.find(k => k.id === keyId);
      if (!key) return;

      Components.showContextMenu(e.pageX, e.pageY, [
        { icon: 'ri-eye-line', label: '키 값 표시', action: 'reveal-key', id: keyId },
        { icon: 'ri-file-copy-line', label: '키 복사', action: 'copy-key', id: keyId },
        { divider: true },
        {
          icon: key.status === 'active' ? 'ri-pause-circle-line' : 'ri-play-circle-line',
          label: key.status === 'active' ? '비활성화' : '활성화',
          action: 'toggle-key',
          id: keyId
        },
        { divider: true },
        { icon: 'ri-delete-bin-line', label: '키 삭제', action: 'delete-key', id: keyId, danger: true }
      ]);
    });

    $(document).on('click', '#context-menu .dropdown__item', function() {
      const action = $(this).data('action');
      const keyId = $(this).data('id');
      Components.hideContextMenu();
      Interactions.handleKeyAction(action, keyId);
    });
  },

  handleKeyAction(action, keyId) {
    const key = AppData.keys.find(k => k.id === keyId);
    if (!key) return;

    if (action === 'reveal-key') {
      // 토스트로 표시 (3초)
      Components.toast('success', `키: ${key.keyValue}`);
    } else if (action === 'copy-key') {
      if (navigator.clipboard) {
        navigator.clipboard.writeText(key.keyValue).then(() => {
          Components.toast('success', '키가 클립보드에 복사되었습니다.');
        });
      }
    } else if (action === 'toggle-key') {
      const isActive = key.status === 'active';
      Components.showToggleConfirm(key.name, isActive, () => {
        key.status = isActive ? 'inactive' : 'active';
        Components.toast('success', `${key.name} 키가 ${isActive ? '비활성화' : '활성화'}되었습니다.`);
        App.updateProviderStats();
        App.renderKeyTable(Interactions.selectedProviderId);
      });
    } else if (action === 'delete-key') {
      Components.showDeleteConfirm(key.name, '키', () => {
        const idx = AppData.keys.findIndex(k => k.id === keyId);
        if (idx !== -1) AppData.keys.splice(idx, 1);
        Components.toast('success', `${key.name} 키가 삭제되었습니다.`);
        App.updateProviderStats();
        App.renderKeyTable(Interactions.selectedProviderId);
      });
    }
  },

  // === 차트 호버 효과 ===
  initChartHoverEffects() {
    $(document).on('mouseenter', '.provider-status-card', function() {
      $(this).css('box-shadow', '0 8px 24px rgba(0,0,0,0.2)');
    }).on('mouseleave', '.provider-status-card', function() {
      $(this).css('box-shadow', '');
    });
  }
};
