window.RouterPrototypeInteractions = (() => {
  let notyf;

  const getNotyf = () => {
    if (!notyf) {
      notyf = new Notyf({
        duration: 2600,
        position: { x: 'right', y: 'top' }
      });
    }
    return notyf;
  };

  const notifySuccess = (message) => getNotyf().success(message);
  const notifyError = (message) => getNotyf().error(message);

  const syncProfileMenu = () => {
    const expanded = $('.router-dropdown').hasClass('is-open');
    $('#btn-profile').attr('aria-expanded', expanded ? 'true' : 'false');
  };

  const validateApiForm = () => {
    const name = $('#api-key-label').val().trim();
    const secret = $('#api-key-value').val().trim();
    const $error = $('#api-form-error');

    if (!name || secret.length < 12) {
      $error.addClass('is-visible').html('<strong>입력 확인이 필요합니다.</strong><br>API 키 이름을 적고, 12자 이상 키를 입력해 주세요. 기술 검증 전에 기본 입력 조건부터 확인합니다.');
      notifyError('API 키 입력값을 다시 확인해 주세요.');
      return false;
    }

    $error.removeClass('is-visible').empty();
    notifySuccess('API 키 연결 정보가 저장되었습니다.');
    return true;
  };

  const validateRoutingForm = () => {
    const routeName = $('#route-name').val().trim();
    const routeTrigger = $('#route-trigger').val().trim();
    const routeCondition = $('#route-condition').val().trim();
    const $error = $('#route-form-error');

    if (!routeName || !routeTrigger || !routeCondition) {
      $error.addClass('is-visible').html('<strong>규칙 설명이 더 필요합니다.</strong><br>운영자가 보고 이해할 수 있도록 이름, 실행 시점, 조건을 모두 적어 주세요.');
      notifyError('라우팅 규칙 항목을 모두 작성해 주세요.');
      return false;
    }

    $error.removeClass('is-visible').empty();
    notifySuccess('라우팅 규칙 초안이 준비되었습니다.');
    return true;
  };

  function startTour() {
    const driver = window.driver.js.driver;
    const tour = driver({
      showProgress: true,
      showButtons: ['previous', 'next', 'close'],
      steps: [
        { element: '.router-progress', popover: { title: '단계형 내비게이션', description: '현재 진행 위치를 한눈에 확인하고 필요한 단계로 안전하게 되돌아갈 수 있습니다.' } },
        { element: '.router-hero', popover: { title: '시작 대시보드', description: '운영 시작 전 확인해야 할 연결 상태와 다음 행동을 30초 안에 파악할 수 있습니다.' } },
        {
          element: '[data-page-target="page-provider"]',
          popover: { title: '공급자 선택으로 이동', description: '여기서 어떤 공급자를 어떤 역할에 연결할지 단계별로 선택합니다.' },
          onNextClick: () => { window.RouterPrototypeApp.navigateTo('page-provider'); setTimeout(() => tour.moveNext(), 320); }
        },
        { element: '#provider-grid', popover: { title: '공급자 선택 카드', description: '공급자별 연결 방식과 지원 범위를 비교해 오배선을 줄일 수 있습니다.' } },
        {
          element: '[data-page-target="page-api"]',
          popover: { title: 'API 키 단계', description: 'API 키 이름과 사용 목적을 분리해 운영 중 키 식별을 쉽게 만듭니다.' },
          onNextClick: () => { window.RouterPrototypeApp.navigateTo('page-api'); setTimeout(() => tour.moveNext(), 320); }
        },
        { element: '#api-form-card', popover: { title: 'API 연결 폼', description: '기술 정보와 쉬운 설명을 함께 보여 주어 처음 설정하는 사용자도 실수 없이 입력할 수 있습니다.' } },
        {
          element: '[data-page-target="page-oauth"]',
          popover: { title: 'OAuth 인증 단계', description: '조직 승인과 재동의 흐름을 순서대로 안내해 복잡한 인증 절차를 단순화합니다.' },
          onNextClick: () => { window.RouterPrototypeApp.navigateTo('page-oauth'); setTimeout(() => tour.moveNext(), 320); }
        },
        { element: '#oauth-timeline', popover: { title: '인증 타임라인', description: '현재 어디까지 진행됐는지와 다음 승인 단계를 명확하게 안내합니다.' } },
        {
          element: '[data-page-target="page-scope"]',
          popover: { title: '권한 확인 단계', description: '필수 권한과 선택 권한을 분리해 필요한 범위만 승인할 수 있게 돕습니다.' },
          onNextClick: () => { window.RouterPrototypeApp.navigateTo('page-scope'); setTimeout(() => tour.moveNext(), 320); }
        },
        { element: '#scope-grid', popover: { title: '권한 검토 리스트', description: '각 권한이 어떤 업무에 쓰이는지 쉽게 설명해 불필요한 권한 요청을 줄입니다.' } },
        {
          element: '[data-page-target="page-routing"]',
          popover: { title: '라우팅 규칙 생성', description: '어떤 요청이 어느 공급자로 가는지 마법사처럼 단계별로 정리합니다.' },
          onNextClick: () => { window.RouterPrototypeApp.navigateTo('page-routing'); setTimeout(() => tour.moveNext(), 320); }
        },
        { element: '#routing-builder', popover: { title: '규칙 생성 마법사', description: '기본 경로와 예비 경로를 함께 정의해 운영 중단 위험을 줄일 수 있습니다.' } },
        {
          element: '[data-page-target="page-plan"]',
          popover: { title: '상품/플랜 구성', description: '운영 규모에 맞는 플랜을 고르고 확장 시점을 미리 준비할 수 있습니다.' },
          onNextClick: () => { window.RouterPrototypeApp.navigateTo('page-plan'); setTimeout(() => tour.moveNext(), 320); }
        },
        { element: '#plan-grid', popover: { title: '플랜 비교 카드', description: '현재 팀 규모와 테스트량에 맞는 선택지를 큰 카드로 비교할 수 있습니다.' } },
        {
          element: '[data-page-target="page-test"]',
          popover: { title: '테스트 시뮬레이션', description: '실제 게시 전에 라우팅이 기대대로 동작하는지 미리 검증할 수 있습니다.' },
          onNextClick: () => { window.RouterPrototypeApp.navigateTo('page-test'); setTimeout(() => tour.moveNext(), 320); }
        },
        { element: '#simulation-panel', popover: { title: '시뮬레이션 패널', description: '요청 예시와 처리 결과를 함께 보여 주어 운영 시작 전 불안을 줄여 줍니다.' } },
        {
          element: '[data-page-target="page-review"]',
          popover: { title: '게시 전 검토', description: '최종 점검 체크리스트로 빠진 설정이 없는지 마지막으로 확인합니다.' },
          onNextClick: () => { window.RouterPrototypeApp.navigateTo('page-review'); setTimeout(() => tour.moveNext(), 320); }
        },
        { element: '#review-checklist', popover: { title: '최종 검토 체크리스트', description: '운영 승인 전에 꼭 필요한 검토 항목만 모아 의사결정을 빠르게 돕습니다.' } },
        {
          element: '[data-page-target="page-launch"]',
          popover: { title: '운영 시작 안내', description: '운영 시작 후 모니터링과 도움말까지 한 화면에서 이어서 확인할 수 있습니다.' },
          onNextClick: () => { window.RouterPrototypeApp.navigateTo('page-launch'); setTimeout(() => tour.moveNext(), 320); }
        },
        { element: '#launch-guide', popover: { title: '시연 마무리', description: '시연을 마칩니다. 궁금한 점이 있으시면 말씀해주세요.' } }
      ]
    });

    tour.drive();
  }

  const bindEvents = () => {
    $(document).on('click', '#btn-tour', startTour);

    $(document).on('click', '[data-page-target]', function () {
      const target = $(this).data('pageTarget');
      window.RouterPrototypeApp.navigateTo(target);
    });

    $(document).on('click keypress', '[data-provider-id]', function (event) {
      if (event.type === 'keypress' && event.key !== 'Enter' && event.key !== ' ') return;
      window.RouterPrototypeApp.updateState({ selectedProvider: $(this).data('providerId') });
      notifySuccess('공급자가 선택되었습니다. 다음 단계로 진행해 보세요.');
    });

    $(document).on('click keypress', '[data-plan-id]', function (event) {
      if (event.type === 'keypress' && event.key !== 'Enter' && event.key !== ' ') return;
      window.RouterPrototypeApp.updateState({ selectedPlan: $(this).data('planId') });
      notifySuccess('플랜 구성이 반영되었습니다.');
    });

    $(document).on('click', '#btn-save-api', validateApiForm);
    $(document).on('click', '#btn-save-route', validateRoutingForm);

    $(document).on('click', '#btn-simulate', function () {
      notifySuccess('테스트 요청 시뮬레이션이 완료되었습니다.');
      $('#simulation-result').html('<strong class="text-lg">시뮬레이션 통과</strong><p class="text-sm text-muted mt-8">예상 라우팅: Anthropic API → 예비 경로 OpenAI Platform. 응답 예상 시간은 5초 이내입니다.</p>');
    });

    $(document).on('click', '#btn-review-publish', function () {
      Swal.fire({
        title: '게시 준비를 완료할까요?',
        text: '설정값과 테스트 결과를 저장한 뒤 운영 시작 단계로 이동합니다.',
        icon: 'question',
        showCancelButton: true,
        confirmButtonText: '게시 준비 완료',
        cancelButtonText: '다시 검토하기'
      }).then((result) => {
        if (result.isConfirmed) {
          window.RouterPrototypeApp.updateState({ publishReady: true });
          notifySuccess('게시 준비 완료 상태로 전환되었습니다.');
          window.RouterPrototypeApp.navigateTo('page-launch');
        }
      });
    });

    $(document).on('click', '#btn-start-ops', function () {
      Swal.fire({
        title: '운영을 시작할까요?',
        text: '운영 시작 후에도 단계별 설정 화면에서 언제든 되돌릴 수 있습니다.',
        icon: 'success',
        showCancelButton: true,
        confirmButtonText: '운영 시작',
        cancelButtonText: '조금 더 검토하기'
      }).then((result) => {
        if (result.isConfirmed) {
          notifySuccess('운영이 시작되었습니다. 초기 모니터링 알림을 확인해 주세요.');
        }
      });
    });

    $(document).on('click', '#btn-profile', function (event) {
      event.stopPropagation();
      $('.router-dropdown').toggleClass('is-open');
      syncProfileMenu();
    });

    $(document).on('click', function () {
      $('.router-dropdown').removeClass('is-open');
      syncProfileMenu();
    });

    $(document).on('click', '.router-dropdown__menu', function (event) {
      event.stopPropagation();
    });

    $(document).on('click', '#btn-copy-route', function () {
      const summary = $('#route-summary').text().trim();
      navigator.clipboard.writeText(summary).then(() => notifySuccess('라우팅 요약이 복사되었습니다.'));
    });

    $(document).on('click', '[data-next-page]', function () {
      window.RouterPrototypeApp.navigateTo($(this).data('nextPage'));
    });

    $(document).on('click', '[data-prev-page]', function () {
      window.RouterPrototypeApp.navigateTo($(this).data('prevPage'));
    });

    $(document).on('keydown', function (event) {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        Swal.fire({
          title: '빠른 이동',
          html: '<p class="text-sm text-muted">상단 단계 카드에서 원하는 화면을 선택해 바로 이동할 수 있습니다.</p>',
          confirmButtonText: '확인'
        });
      }

      if (event.key === 'Escape') {
        $('.router-dropdown').removeClass('is-open');
        syncProfileMenu();
      }
    });
  };

  const initTooltips = () => {
    if (window.tippy) {
      tippy('[data-tooltip]', {
        theme: 'light-border',
        arrow: true,
        placement: 'top'
      });
    }
  };

  return {
    bindEvents,
    initTooltips,
    startTour,
    validateApiForm,
    validateRoutingForm
  };
})();
