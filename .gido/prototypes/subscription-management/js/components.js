/**
 * components.js - Library Initializations
 * 구독시스템 관리 프로토타입
 */

$(function(){
  'use strict';

  // ========================================
  // SweetAlert2 - Delete Confirm
  // ========================================
  $(document).on('click', '.btn-cancel-subscription', function(e){
    e.preventDefault();
    var name = $(this).data('name') || '이 구독';
    Swal.fire({
      title: '구독을 해지하시겠습니까?',
      html: '<strong>' + name + '</strong>을(를) 해지하면 복구할 수 없습니다.<br><small style="color:#64748b">현재 결제 주기 종료까지 서비스 이용이 가능합니다.</small>',
      icon: 'warning',
      showCancelButton: true,
      confirmButtonColor: '#EF4444',
      cancelButtonColor: '#64748B',
      confirmButtonText: '해지하기',
      cancelButtonText: '취소',
      reverseButtons: true
    }).then(function(result){
      if(result.isConfirmed){
        Swal.fire({
          title: '해지 완료',
          text: '구독이 해지되었습니다.',
          icon: 'success',
          timer: 1500,
          showConfirmButton: false
        });
      }
    });
  });

  // Plan change confirm
  $(document).on('click', '.btn-change-plan', function(e){
    e.preventDefault();
    var plan = $(this).data('plan') || '새 플랜';
    Swal.fire({
      title: '플랜을 변경하시겠습니까?',
      html: '<strong>' + plan + '</strong>(으)로 변경됩니다.<br>변경 시 즉시 적용되며 요금은 일할 계산됩니다.',
      icon: 'question',
      showCancelButton: true,
      confirmButtonColor: '#4F46E5',
      cancelButtonColor: '#64748B',
      confirmButtonText: '변경하기',
      cancelButtonText: '취소'
    }).then(function(result){
      if(result.isConfirmed){
        showToast('플랜이 변경되었습니다', 'success');
      }
    });
  });

  // ========================================
  // Save Button Toast
  // ========================================
  $(document).on('click', '.btn-save', function(e){
    e.preventDefault();
    showToast('저장되었습니다', 'success');
  });

  // ========================================
  // Flatpickr - Date Picker
  // ========================================
  if(typeof flatpickr !== 'undefined'){
    flatpickr('.date-picker', {
      locale: 'ko',
      dateFormat: 'Y-m-d',
      allowInput: true,
      disableMobile: true
    });
    flatpickr('.date-range', {
      locale: 'ko',
      mode: 'range',
      dateFormat: 'Y-m-d',
      allowInput: true,
      disableMobile: true
    });
  }

  // ========================================
  // Tom Select - Searchable Dropdown
  // ========================================
  if(typeof TomSelect !== 'undefined'){
    $('.tom-select').each(function(){
      new TomSelect(this, {
        create: false,
        sortField: { field: 'text', direction: 'asc' },
        placeholder: $(this).attr('placeholder') || '선택하세요...'
      });
    });
  }

  // ========================================
  // ApexCharts - Dashboard Charts
  // ========================================
  if(typeof ApexCharts !== 'undefined'){
    // MRR Trend Chart
    var mrrChartEl = document.querySelector('#mrrChart');
    if(mrrChartEl){
      var mrrOptions = {
        chart: {
          type: 'area',
          height: 280,
          toolbar: { show: false },
          fontFamily: 'Pretendard Variable, sans-serif',
          animations: {
            enabled: true,
            easing: 'easeinout',
            speed: 800
          }
        },
        series: [{
          name: 'MRR',
          data: [38.2, 40.5, 42.1, 43.8, 45.2, 46.9, 48.5]
        }],
        colors: ['#4F46E5'],
        fill: {
          type: 'gradient',
          gradient: {
            shadeIntensity: 1,
            opacityFrom: 0.4,
            opacityTo: 0.05,
            stops: [0, 90, 100]
          }
        },
        stroke: {
          curve: 'smooth',
          width: 2.5
        },
        xaxis: {
          categories: ['9월', '10월', '11월', '12월', '1월', '2월', '3월'],
          axisBorder: { show: false },
          axisTicks: { show: false }
        },
        yaxis: {
          labels: {
            formatter: function(val){ return '₩' + val + 'M'; }
          }
        },
        grid: {
          borderColor: '#E2E8F0',
          strokeDashArray: 4,
          padding: { left: 10, right: 10 }
        },
        tooltip: {
          theme: 'light',
          y: {
            formatter: function(val){ return '₩' + val + ',000,000'; }
          }
        }
      };
      new ApexCharts(mrrChartEl, mrrOptions).render();
    }

    // Plan Distribution Chart
    var planChartEl = document.querySelector('#planChart');
    if(planChartEl){
      var planOptions = {
        chart: {
          type: 'donut',
          height: 260,
          fontFamily: 'Pretendard Variable, sans-serif'
        },
        series: [687, 423, 137],
        labels: ['Basic', 'Pro', 'Enterprise'],
        colors: ['#94A3B8', '#4F46E5', '#1E293B'],
        legend: {
          position: 'bottom',
          fontFamily: 'Pretendard Variable, sans-serif',
          fontSize: '13px'
        },
        plotOptions: {
          pie: {
            donut: {
              size: '68%',
              labels: {
                show: true,
                total: {
                  show: true,
                  label: '총 구독',
                  fontSize: '13px',
                  fontFamily: 'Pretendard Variable, sans-serif',
                  color: '#64748B',
                  formatter: function(w){
                    return w.globals.seriesTotals.reduce(function(a, b){ return a + b; }, 0).toLocaleString();
                  }
                },
                value: {
                  fontSize: '24px',
                  fontWeight: 700,
                  color: '#1E293B'
                }
              }
            }
          }
        },
        dataLabels: { enabled: false },
        tooltip: {
          y: {
            formatter: function(val){ return val + '건'; }
          }
        }
      };
      new ApexCharts(planChartEl, planOptions).render();
    }
  }

  // ========================================
  // iMask - Input Masking
  // ========================================
  if(typeof IMask !== 'undefined'){
    $('.input-phone').each(function(){
      IMask(this, { mask: '000-0000-0000' });
    });
    $('.input-money').each(function(){
      IMask(this, {
        mask: Number,
        thousandsSeparator: ',',
        scale: 0
      });
    });
  }

});

// ========================================
// Sample Data for Tables
// ========================================
var subscriptionData = [
  { id: 'SUB-2847', customer: '김영희', email: 'k***@naver.com', plan: 'Pro', status: 'active', nextPayment: '2026-03-15', mrr: 49900 },
  { id: 'SUB-2846', customer: '이상원', email: 'l***@gmail.com', plan: 'Enterprise', status: 'active', nextPayment: '2026-03-12', mrr: 199000 },
  { id: 'SUB-2845', customer: '박지민', email: 'p***@company.co.kr', plan: 'Basic', status: 'failed', nextPayment: '2026-03-08', mrr: 19900 },
  { id: 'SUB-2844', customer: '최수현', email: 'c***@kakao.com', plan: 'Pro', status: 'active', nextPayment: '2026-03-10', mrr: 49900 },
  { id: 'SUB-2843', customer: '정다은', email: 'j***@samsung.com', plan: 'Pro', status: 'canceling', nextPayment: '2026-03-20', mrr: 49900 },
  { id: 'SUB-2842', customer: '강민수', email: 'k***@naver.com', plan: 'Basic', status: 'active', nextPayment: '2026-03-11', mrr: 19900 },
  { id: 'SUB-2841', customer: '윤서연', email: 'y***@gmail.com', plan: 'Enterprise', status: 'active', nextPayment: '2026-03-05', mrr: 199000 },
  { id: 'SUB-2840', customer: '임재훈', email: 'l***@company.co.kr', plan: 'Pro', status: 'failed', nextPayment: '2026-03-06', mrr: 49900 },
  { id: 'SUB-2839', customer: '한소희', email: 'h***@kakao.com', plan: 'Basic', status: 'active', nextPayment: '2026-03-18', mrr: 19900 },
  { id: 'SUB-2838', customer: '오준혁', email: 'o***@samsung.com', plan: 'Pro', status: 'active', nextPayment: '2026-03-14', mrr: 49900 }
];

var paymentData = [
  { id: 'PAY-9823', subscription: 'SUB-2847', customer: '김영희', amount: 49900, method: '신한카드 **** 1234', status: 'completed', date: '2026-03-01' },
  { id: 'PAY-9822', subscription: 'SUB-2846', customer: '이상원', amount: 199000, method: '국민카드 **** 5678', status: 'completed', date: '2026-03-01' },
  { id: 'PAY-9821', subscription: 'SUB-2845', customer: '박지민', amount: 19900, method: '농협카드 **** 9012', status: 'failed', date: '2026-02-28' },
  { id: 'PAY-9820', subscription: 'SUB-2844', customer: '최수현', amount: 49900, method: '카카오페이', status: 'completed', date: '2026-02-27' },
  { id: 'PAY-9819', subscription: 'SUB-2843', customer: '정다은', amount: 49900, method: '토스', status: 'completed', date: '2026-02-26' },
  { id: 'PAY-9818', subscription: 'SUB-2842', customer: '강민수', amount: 19900, method: '네이버페이', status: 'completed', date: '2026-02-25' },
  { id: 'PAY-9817', subscription: 'SUB-2841', customer: '윤서연', amount: 199000, method: '기업카드 **** 3456', status: 'completed', date: '2026-02-24' },
  { id: 'PAY-9816', subscription: 'SUB-2840', customer: '임재훈', amount: 49900, method: '우리카드 **** 7890', status: 'failed', date: '2026-02-23' }
];
