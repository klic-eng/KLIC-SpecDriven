/**
 * main.js - Core Interactions
 * 구독시스템 관리 프로토타입
 */

$(function(){
  'use strict';

  // ========================================
  // Sidebar Toggle
  // ========================================
  $('.sidebar-toggle').on('click', function(){
    $('.sidebar').toggleClass('sidebar-collapsed');
    $('.main-content').toggleClass('expanded');
  });

  // Mobile sidebar
  if($(window).width() < 1024){
    $('.sidebar-toggle').on('click', function(){
      $('.sidebar').toggleClass('mobile-open');
    });
    $(document).on('click', function(e){
      if(!$(e.target).closest('.sidebar, .sidebar-toggle').length){
        $('.sidebar').removeClass('mobile-open');
      }
    });
  }

  // ========================================
  // Dropdown
  // ========================================
  $(document).on('click', '.dropdown-toggle', function(e){
    e.stopPropagation();
    $(this).closest('.dropdown').toggleClass('open');
  });
  $(document).on('click', function(){
    $('.dropdown.open').removeClass('open');
  });

  // ========================================
  // Tabs
  // ========================================
  $(document).on('click', '.tab-nav a', function(e){
    e.preventDefault();
    var target = $($(this).attr('href'));
    $(this).addClass('active').siblings().removeClass('active');
    target.addClass('active').siblings('.tab-content').removeClass('active');
  });

  // ========================================
  // Table Row Click
  // ========================================
  $(document).on('click', '.data-table tbody tr[data-href]', function(){
    window.location = $(this).data('href');
  });

  // ========================================
  // CountUp Animation for KPI Cards
  // ========================================
  if(typeof countUp !== 'undefined'){
    $('.stat-value[data-count]').each(function(){
      var el = this;
      var target = parseFloat($(el).data('count'));
      var opts = { duration: 2, separator: ',', decimal: '.' };
      if(target % 1 !== 0) opts.decimalPlaces = 1;

      // Check for currency
      if($(el).data('prefix')){
        opts.prefix = $(el).data('prefix');
      }
      if($(el).data('suffix')){
        opts.suffix = $(el).data('suffix');
      }

      var cu = new countUp.CountUp(el, target, opts);
      cu.start();
    });
  }

  // ========================================
  // Tippy.js Tooltips
  // ========================================
  if(typeof tippy !== 'undefined'){
    tippy('[data-tippy-content]', {
      theme: 'light-border',
      animation: 'shift-away-subtle',
      duration: [200, 150]
    });
  }

  // ========================================
  // Notyf Toast Instance
  // ========================================
  window.notyf = null;
  if(typeof Notyf !== 'undefined'){
    window.notyf = new Notyf({
      duration: 3000,
      position: { x: 'right', y: 'top' },
      ripple: true,
      dismissible: true
    });
  }

  // Toast helper
  window.showToast = function(msg, type){
    if(window.notyf){
      if(type === 'success') window.notyf.success(msg);
      else if(type === 'error') window.notyf.error(msg);
      else window.notyf.success(msg);
    } else {
      alert(msg);
    }
  };

  // ========================================
  // Sidebar Menu Active State
  // ========================================
  var currentPath = window.location.pathname.split('/').pop();
  $('.sidebar-menu a').each(function(){
    var href = $(this).attr('href');
    if(href === currentPath || (currentPath === '' && href === 'index.html')){
      $(this).addClass('active');
    }
  });

});
