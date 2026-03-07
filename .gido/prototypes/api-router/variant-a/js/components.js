// API Router - Components
// 공통 컴포넌트: 모달, 드롭다운, 토스트, 배지

const Components = {

  // === Notyf 토스트 초기화 ===
  _notyf: null,

  getNotyf() {
    if (!this._notyf && window.Notyf) {
      this._notyf = new Notyf({
        duration: 3000,
        position: { x: 'right', y: 'bottom' },
        types: [
          {
            type: 'success',
            background: 'var(--color-success)',
            icon: { className: 'ri-checkbox-circle-fill', tagName: 'i', color: 'white' }
          },
          {
            type: 'error',
            background: 'var(--color-error)',
            icon: { className: 'ri-error-warning-fill', tagName: 'i', color: 'white' }
          }
        ]
      });
    }
    return this._notyf;
  },

  toast(type, message) {
    const notyf = this.getNotyf();
    if (!notyf) return;
    if (type === 'success') notyf.success(message);
    else if (type === 'error') notyf.error(message);
  },

  // === 배지 생성 ===
  statusBadge(status) {
    const map = {
      active: { cls: 'badge--success', label: 'Active' },
      degraded: { cls: 'badge--warning', label: 'Degraded' },
      inactive: { cls: 'badge--neutral', label: 'Inactive' }
    };
    const cfg = map[status] || map.inactive;
    return `<span class="badge ${cfg.cls}">${cfg.label}</span>`;
  },

  envBadge(env) {
    const map = {
      production: '<span class="badge badge--error" style="font-size:10px;">PROD</span>',
      staging: '<span class="badge badge--warning" style="font-size:10px;">STG</span>',
      development: '<span class="badge badge--neutral" style="font-size:10px;">DEV</span>'
    };
    return map[env] || map.development;
  },

  ruleBadge(status) {
    const map = {
      active: '<span class="badge badge--success">활성</span>',
      degraded: '<span class="badge badge--warning">저하</span>',
      inactive: '<span class="badge badge--neutral">비활성</span>'
    };
    return map[status] || map.inactive;
  },

  providerLogo(provider) {
    const p = AppData.providers.find(pr => pr.id === provider);
    if (!p) return '';
    return `<div class="provider-card__logo" style="background:${p.color}">${p.shortName}</div>`;
  },

  // === 마스킹 키 렌더링 ===
  keyCell(key) {
    return `
      <div class="key-value-cell">
        <span class="key-value-masked" data-key-id="${key.id}" data-revealed="false">
          ${key.keyMasked}
        </span>
        <button class="key-reveal-btn" data-key-id="${key.id}" aria-label="키 값 표시">
          <i class="ri-eye-line"></i> 표시
        </button>
        <button class="btn" style="padding:2px 6px;font-size:11px;height:22px;" title="복사"
          data-clipboard-text="${key.keyValue}" aria-label="키 복사">
          <i class="ri-file-copy-line"></i>
        </button>
      </div>
    `;
  },

  // === 폼 스위치 렌더링 ===
  formSwitch(isOn, keyId) {
    const onClass = isOn ? 'on' : '';
    return `
      <div class="form-switch ${onClass}" data-key-id="${keyId}" role="switch" aria-checked="${isOn}" tabindex="0">
        <div class="form-switch__track">
          <div class="form-switch__thumb"></div>
        </div>
      </div>
    `;
  },

  // === 컨텍스트 메뉴 ===
  showContextMenu(x, y, items) {
    this.hideContextMenu();
    const menu = document.createElement('div');
    menu.className = 'context-menu visible';
    menu.id = 'context-menu';
    menu.style.left = `${x}px`;
    menu.style.top = `${y}px`;

    menu.innerHTML = items.map(item => {
      if (item.divider) return '<div class="dropdown__divider"></div>';
      return `
        <button class="dropdown__item ${item.danger ? 'dropdown__item--danger' : ''}"
          data-action="${item.action}" data-id="${item.id || ''}">
          <i class="${item.icon}"></i>
          ${item.label}
        </button>
      `;
    }).join('');

    document.body.appendChild(menu);

    setTimeout(() => {
      $(document).one('click.contextmenu', () => this.hideContextMenu());
    }, 10);

    return menu;
  },

  hideContextMenu() {
    $('#context-menu').remove();
  },

  // === 삭제 확인 모달 (이름 재입력) ===
  showDeleteConfirm(itemName, itemType, onConfirm) {
    const overlay = $('#modal-delete');
    overlay.find('.modal__desc').html(
      `<strong>${itemName}</strong> ${itemType}을(를) 삭제하려면 아래에 키 이름을 정확히 입력하세요. 이 작업은 되돌릴 수 없습니다.`
    );
    overlay.find('#delete-confirm-input').val('').attr('placeholder', itemName);
    overlay.find('#delete-confirm-btn').prop('disabled', true);
    overlay.addClass('visible');

    overlay.find('#delete-confirm-input').off('input').on('input', function() {
      const val = $(this).val().trim();
      overlay.find('#delete-confirm-btn').prop('disabled', val !== itemName);
    });

    overlay.find('#delete-confirm-btn').off('click').on('click', function() {
      overlay.removeClass('visible');
      onConfirm();
    });

    overlay.find('[data-action="close-modal"]').off('click.del').on('click.del', () => {
      overlay.removeClass('visible');
    });
  },

  // === 토글 확인 모달 ===
  showToggleConfirm(keyName, isCurrentlyActive, onConfirm, onCancel) {
    const action = isCurrentlyActive ? '비활성화' : '활성화';
    const iconClass = isCurrentlyActive ? 'modal__icon--warning' : 'modal__icon--info';
    const iconRi = isCurrentlyActive ? 'ri-pause-circle-fill' : 'ri-play-circle-fill';
    const btnClass = isCurrentlyActive ? 'btn--danger' : 'btn--primary';

    const overlay = $('#modal-toggle');
    overlay.find('.modal__icon').attr('class', `modal__icon ${iconClass}`).find('i').attr('class', iconRi);
    overlay.find('.modal__title').text(`키 ${action}`);
    overlay.find('.modal__desc').html(
      `<strong>${keyName}</strong> 키를 ${action}하시겠습니까?${isCurrentlyActive ? '<br><small style="color:var(--color-text-muted)">비활성화 시 해당 키로 라우팅된 요청이 폴백 처리됩니다.</small>' : ''}`
    );
    overlay.find('#toggle-confirm-btn').attr('class', `btn ${btnClass}`).text(`${action}하기`);
    overlay.addClass('visible');

    overlay.find('#toggle-confirm-btn').off('click.toggle').on('click.toggle', function() {
      overlay.removeClass('visible');
      onConfirm();
    });

    overlay.find('[data-action="close-modal"]').off('click.tog').on('click.tog', () => {
      overlay.removeClass('visible');
      onCancel && onCancel();
    });
  },

  // === 키 생성 모달 ===
  showAddKeyModal(providerId, onSave) {
    const overlay = $('#modal-add-key');
    const provider = AppData.providers.find(p => p.id === providerId);

    overlay.find('#new-key-provider').text(provider ? provider.name : providerId);
    overlay.find('#new-key-name').val('');
    overlay.find('#new-key-value').val('');
    overlay.find('#new-key-env').val('production');
    overlay.find('.form-error').text('');
    overlay.addClass('visible');

    overlay.find('#add-key-btn').off('click.add').on('click.add', function() {
      const name = overlay.find('#new-key-name').val().trim();
      const keyVal = overlay.find('#new-key-value').val().trim();
      const env = overlay.find('#new-key-env').val();

      if (!name) {
        overlay.find('#new-key-name').siblings('.form-error').text('키 이름을 입력하세요.');
        return;
      }
      if (!keyVal) {
        overlay.find('#new-key-value').siblings('.form-error').text('API 키 값을 입력하세요.');
        return;
      }

      overlay.removeClass('visible');
      onSave({ name, keyVal, env, providerId });
    });

    overlay.find('[data-action="close-modal"]').off('click.addkey').on('click.addkey', () => {
      overlay.removeClass('visible');
    });
  },

  // === 컴플라이언스 저장 경고 모달 ===
  showComplianceSaveWarning(onConfirm) {
    const overlay = $('#modal-compliance-save');
    overlay.addClass('visible');

    overlay.find('#compliance-save-btn').off('click.comp').on('click.comp', function() {
      overlay.removeClass('visible');
      onConfirm();
    });

    overlay.find('[data-action="close-modal"]').off('click.comp').on('click.comp', () => {
      overlay.removeClass('visible');
    });
  },

  // === 프로바이더 카드 렌더링 ===
  renderProviderCard(provider) {
    const statusMap = {
      active: { cls: 'badge--success', label: 'Active' },
      degraded: { cls: 'badge--warning', label: 'Degraded' },
      inactive: { cls: 'badge--neutral', label: 'Inactive' }
    };
    const s = statusMap[provider.status] || statusMap.inactive;
    const latencyColor = provider.avgLatency < 300 ? 'var(--color-success)' : provider.avgLatency < 500 ? 'var(--color-warning)' : 'var(--color-error)';

    return `
      <div class="card--interactive" data-provider-id="${provider.id}" role="button" tabindex="0"
        aria-label="${provider.name} 프로바이더 선택">
        <div class="provider-card__logo" style="background:${provider.color}">
          ${provider.shortName}
        </div>
        <div class="provider-card__info">
          <div class="provider-card__name">${provider.name}</div>
          <div class="provider-card__stats">키 ${provider.keyCount}개 · 활성 ${provider.activeKeys}개</div>
        </div>
        <div class="provider-card__status">
          <span class="badge ${s.cls}">${s.label}</span>
          ${provider.avgLatency > 0 ? `<span style="font-size:11px;color:${latencyColor};">${provider.avgLatency}ms</span>` : ''}
        </div>
      </div>
    `;
  },

  // === 규칙 행 렌더링 ===
  renderRuleRow(rule) {
    const conditionChips = rule.conditions.length > 0
      ? rule.conditions.map(c => {
          const cls = c.type === 'model' ? 'chip--model' : 'chip--tag';
          return `<span class="chip ${cls}">${c.value}</span>`;
        }).join('')
      : '<span class="chip">모든 요청</span>';

    const targetProvider = AppData.providers.find(p => p.id === rule.targetProvider);
    const priorityClass = rule.priority === 99 ? 'style="opacity:0.5;"' : '';

    return `
      <div class="rule-row" data-rule-id="${rule.id}" ${priorityClass}>
        <i class="ri-drag-move-fill rule-row__handle" title="드래그하여 순서 변경"></i>
        <div class="rule-row__priority">${rule.priority === 99 ? '∞' : rule.priority}</div>
        <div class="rule-row__info">
          <div class="rule-row__name">${rule.name}</div>
          <div class="rule-row__conditions">${conditionChips}</div>
        </div>
        <div class="rule-row__target">
          ${Components.ruleBadge(rule.status)}
          <span class="rule-row__target-label">${targetProvider ? targetProvider.name : rule.targetProvider}</span>
          <span style="font-size:11px;color:var(--color-text-muted)">${rule.matchRate}</span>
        </div>
      </div>
    `;
  },

  // === 수 포맷팅 ===
  formatNumber(num) {
    if (num >= 1000000) return (num / 1000000).toFixed(1) + 'M';
    if (num >= 1000) return (num / 1000).toFixed(1) + 'K';
    return num.toString();
  },

  formatNumberFull(num) {
    return num.toLocaleString('ko-KR');
  }
};
