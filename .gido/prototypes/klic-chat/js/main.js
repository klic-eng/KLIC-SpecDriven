/* ========================================
   KLIC-Chat - Main JavaScript
   Chat UI Interactions
   ======================================== */

document.addEventListener('DOMContentLoaded', function() {
  initServerSidebar();
  initChannelSidebar();
  initMessageInput();
  initSearchPanel();
  initNotifications();
  initThreadPanel();
  initMemberList();
  initEmojiPicker();
});

/* ========================================
   Server Sidebar
   ======================================== */
function initServerSidebar() {
  const serverIcons = document.querySelectorAll('.server-icon');

  serverIcons.forEach(icon => {
    icon.addEventListener('click', function() {
      // Remove active from all
      serverIcons.forEach(i => i.classList.remove('active'));
      // Add active to clicked
      this.classList.add('active');

      // Update channel list for selected server
      const serverId = this.dataset.server;
      if (serverId) {
        updateChannelList(serverId);
      }
    });
  });
}

/* ========================================
   Channel Sidebar
   ======================================== */
function initChannelSidebar() {
  // Category collapse
  const categoryHeaders = document.querySelectorAll('.category-header');

  categoryHeaders.forEach(header => {
    header.addEventListener('click', function() {
      this.classList.toggle('collapsed');
      const channels = this.nextElementSibling;
      if (channels) {
        channels.style.display = this.classList.contains('collapsed') ? 'none' : 'block';
      }
    });
  });

  // Channel selection
  const channelItems = document.querySelectorAll('.channel-item');

  channelItems.forEach(item => {
    item.addEventListener('click', function() {
      channelItems.forEach(i => i.classList.remove('active'));
      this.classList.add('active');

      // Update channel header
      const channelName = this.querySelector('.channel-name').textContent;
      const channelIcon = this.querySelector('.channel-icon').textContent;
      updateChannelHeader(channelName, channelIcon);
    });
  });

  // Server header dropdown
  const serverHeader = document.querySelector('.server-header');
  if (serverHeader) {
    serverHeader.addEventListener('click', function() {
      this.classList.toggle('expanded');
    });
  }
}

function updateChannelHeader(name, icon) {
  const header = document.querySelector('.channel-header-left');
  if (header) {
    header.querySelector('.channel-icon').textContent = icon;
    header.querySelector('h3').textContent = name;
  }
}

function updateChannelList(serverId) {
  console.log('Loading channels for server:', serverId);
  // In real app, this would fetch from API
}

/* ========================================
   Message Input
   ======================================== */
function initMessageInput() {
  const textarea = document.querySelector('.input-textarea');
  const sendBtn = document.querySelector('.send-btn');
  const charCount = document.querySelector('.char-count');

  if (!textarea) return;

  // Auto-resize
  textarea.addEventListener('input', function() {
    this.style.height = 'auto';
    this.style.height = Math.min(this.scrollHeight, 200) + 'px';

    // Update character count
    if (charCount) {
      const remaining = 2000 - this.value.length;
      charCount.textContent = `${remaining}자 남음`;
      charCount.style.color = remaining < 100 ? 'var(--error)' : 'var(--gray-500)';
    }

    // Enable/disable send button
    if (sendBtn) {
      sendBtn.disabled = this.value.trim().length === 0;
    }

    // Handle @ mentions
    handleMentions(this);
  });

  // Send on Enter (Shift+Enter for newline)
  textarea.addEventListener('keydown', function(e) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      sendMessage();
    }
  });

  // Send button click
  if (sendBtn) {
    sendBtn.addEventListener('click', sendMessage);
  }

  // Toolbar buttons
  const toolBtns = document.querySelectorAll('.input-toolbar .tool-btn');
  toolBtns.forEach(btn => {
    btn.addEventListener('click', function() {
      const action = this.dataset.action;
      handleToolbarAction(action);
    });
  });
}

function sendMessage() {
  const textarea = document.querySelector('.input-textarea');
  if (!textarea || !textarea.value.trim()) return;

  const content = textarea.value.trim();

  // Add message to UI (in real app, would send to server)
  addMessageToUI({
    id: Date.now(),
    user: {
      name: '나',
      avatar: 'K',
      isMe: true
    },
    content: content,
    timestamp: new Date().toLocaleTimeString('ko-KR', { hour: '2-digit', minute: '2-digit' })
  });

  // Clear input
  textarea.value = '';
  textarea.style.height = 'auto';

  // Update send button
  const sendBtn = document.querySelector('.send-btn');
  if (sendBtn) sendBtn.disabled = true;
}

function addMessageToUI(message) {
  const messageArea = document.querySelector('.message-area');
  if (!messageArea) return;

  const messageEl = document.createElement('div');
  messageEl.className = 'message-group';
  messageEl.innerHTML = `
    <div class="avatar md circle">${message.user.avatar}</div>
    <div class="content">
      <div class="header">
        <span class="username">${message.user.name}</span>
        <span class="timestamp">오늘 ${message.timestamp}</span>
      </div>
      <div class="body">${formatMessage(message.content)}</div>
    </div>
  `;

  messageArea.appendChild(messageEl);
  messageArea.scrollTop = messageArea.scrollHeight;
}

function formatMessage(content) {
  // Format mentions
  content = content.replace(/@(\w+)/g, '<span class="mention">@$1</span>');

  // Format code blocks
  content = content.replace(/```(\w+)?\n([\s\S]*?)```/g, '<pre><code>$2</code></pre>');

  // Format inline code
  content = content.replace(/`([^`]+)`/g, '<code>$1</code>');

  // Format bold
  content = content.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');

  // Format italic
  content = content.replace(/\*([^*]+)\*/g, '<em>$1</em>');

  return content;
}

function handleMentions(textarea) {
  const value = textarea.value;
  const cursorPos = textarea.selectionStart;

  // Check if we're typing a mention
  const textBeforeCursor = value.substring(0, cursorPos);
  const mentionMatch = textBeforeCursor.match(/@(\w*)$/);

  if (mentionMatch) {
    const query = mentionMatch[1];
    showMentionPopover(query, textarea);
  } else {
    hideMentionPopover();
  }
}

function showMentionPopover(query, textarea) {
  console.log('Show mention popover for:', query);
  // In real app, would show user list filtered by query
}

function hideMentionPopover() {
  // Hide mention popover
}

function handleToolbarAction(action) {
  const textarea = document.querySelector('.input-textarea');
  if (!textarea) return;

  switch(action) {
    case 'emoji':
      toggleEmojiPicker();
      break;
    case 'attach':
      console.log('Attach file');
      break;
    case 'gif':
      console.log('GIF picker');
      break;
    case 'mention':
      textarea.value += '@';
      textarea.focus();
      break;
  }
}

/* ========================================
   Search Panel
   ======================================== */
function initSearchPanel() {
  const searchToggle = document.querySelector('[data-toggle="search"]');
  const searchPanel = document.querySelector('.search-panel');
  const searchInput = document.querySelector('.search-input');
  const searchTabs = document.querySelectorAll('.search-tab');

  if (searchToggle && searchPanel) {
    searchToggle.addEventListener('click', function() {
      searchPanel.classList.toggle('active');
      if (searchPanel.classList.contains('active')) {
        searchInput.focus();
      }
    });
  }

  // Close on click outside
  document.addEventListener('click', function(e) {
    if (searchPanel && !searchPanel.contains(e.target) &&
        !searchToggle?.contains(e.target)) {
      searchPanel.classList.remove('active');
    }
  });

  // Tab switching
  searchTabs.forEach(tab => {
    tab.addEventListener('click', function() {
      searchTabs.forEach(t => t.classList.remove('active'));
      this.classList.add('active');

      const tabType = this.dataset.tab;
      updateSearchResults(tabType);
    });
  });

  // Search input
  if (searchInput) {
    let debounceTimer;
    searchInput.addEventListener('input', function() {
      clearTimeout(debounceTimer);
      debounceTimer = setTimeout(() => {
        performSearch(this.value);
      }, 300);
    });
  }
}

function performSearch(query) {
  console.log('Searching for:', query);
  // In real app, would call search API
}

function updateSearchResults(tabType) {
  console.log('Switching to tab:', tabType);
}

/* ========================================
   Notifications
   ======================================== */
function initNotifications() {
  const notifToggle = document.querySelector('[data-toggle="notifications"]');
  const notifDropdown = document.querySelector('.notification-dropdown');

  if (notifToggle && notifDropdown) {
    notifToggle.addEventListener('click', function(e) {
      e.stopPropagation();
      notifDropdown.classList.toggle('active');
    });

    // Close on click outside
    document.addEventListener('click', function(e) {
      if (!notifDropdown.contains(e.target)) {
        notifDropdown.classList.remove('active');
      }
    });
  }

  // Mark as read
  const notifItems = document.querySelectorAll('.notification-item');
  notifItems.forEach(item => {
    item.addEventListener('click', function() {
      this.classList.remove('unread');
      updateNotificationBadge();
    });
  });
}

function updateNotificationBadge() {
  const unreadCount = document.querySelectorAll('.notification-item.unread').length;
  const badge = document.querySelector('.notification-badge');

  if (badge) {
    if (unreadCount === 0) {
      badge.style.display = 'none';
    } else {
      badge.textContent = unreadCount;
      badge.style.display = 'flex';
    }
  }
}

/* ========================================
   Thread Panel
   ======================================== */
function initThreadPanel() {
  const threadIndicators = document.querySelectorAll('.thread-indicator');
  const threadPanel = document.querySelector('.thread-panel');
  const closeBtn = document.querySelector('.thread-header .close-btn');

  threadIndicators.forEach(indicator => {
    indicator.addEventListener('click', function(e) {
      e.stopPropagation();
      if (threadPanel) {
        threadPanel.classList.add('open');
      }
    });
  });

  if (closeBtn && threadPanel) {
    closeBtn.addEventListener('click', function() {
      threadPanel.classList.remove('open');
    });
  }
}

/* ========================================
   Member List
   ======================================== */
function initMemberList() {
  const toggleBtn = document.querySelector('[data-toggle="members"]');
  const memberList = document.querySelector('.member-list');

  if (toggleBtn && memberList) {
    toggleBtn.addEventListener('click', function() {
      this.classList.toggle('active');
      memberList.style.display = memberList.style.display === 'none' ? 'flex' : 'none';
    });
  }
}

/* ========================================
   Emoji Picker
   ======================================== */
function initEmojiPicker() {
  const picker = document.querySelector('.emoji-picker');
  const categoryBtns = document.querySelectorAll('.emoji-category-btn');
  const emojiItems = document.querySelectorAll('.emoji-item');

  // Category switching
  categoryBtns.forEach(btn => {
    btn.addEventListener('click', function() {
      categoryBtns.forEach(b => b.classList.remove('active'));
      this.classList.add('active');

      const category = this.dataset.category;
      filterEmojis(category);
    });
  });

  // Emoji selection
  emojiItems.forEach(item => {
    item.addEventListener('click', function() {
      const emoji = this.textContent;
      insertEmoji(emoji);
      toggleEmojiPicker(false);
    });
  });
}

function toggleEmojiPicker(show) {
  const picker = document.querySelector('.emoji-picker');
  if (picker) {
    picker.classList.toggle('active', show);
  }
}

function filterEmojis(category) {
  console.log('Filter emojis by:', category);
}

function insertEmoji(emoji) {
  const textarea = document.querySelector('.input-textarea');
  if (textarea) {
    const start = textarea.selectionStart;
    const end = textarea.selectionEnd;
    const value = textarea.value;

    textarea.value = value.substring(0, start) + emoji + value.substring(end);
    textarea.selectionStart = textarea.selectionEnd = start + emoji.length;
    textarea.focus();
  }
}

/* ========================================
   Tooltips
   ======================================== */
function showTooltip(element, text, position = 'top') {
  hideTooltip();

  const tooltip = document.createElement('div');
  tooltip.className = `tooltip ${position}`;
  tooltip.textContent = text;
  document.body.appendChild(tooltip);

  const rect = element.getBoundingClientRect();
  if (position === 'top') {
    tooltip.style.bottom = (window.innerHeight - rect.top + 8) + 'px';
    tooltip.style.left = (rect.left + rect.width / 2 - tooltip.offsetWidth / 2) + 'px';
  } else if (position === 'bottom') {
    tooltip.style.top = (rect.bottom + 8) + 'px';
    tooltip.style.left = (rect.left + rect.width / 2 - tooltip.offsetWidth / 2) + 'px';
  }

  setTimeout(() => tooltip.classList.add('visible'), 0);
}

function hideTooltip() {
  const tooltip = document.querySelector('.tooltip');
  if (tooltip) tooltip.remove();
}

// Add tooltip listeners
document.querySelectorAll('[data-tooltip]').forEach(el => {
  el.addEventListener('mouseenter', function() {
    showTooltip(this, this.dataset.tooltip, this.dataset.tooltipPosition || 'top');
  });
  el.addEventListener('mouseleave', hideTooltip);
});

/* ========================================
   AI Streaming Simulation
   ======================================== */
function simulateAIStream(message) {
  const messageArea = document.querySelector('.message-area');
  if (!messageArea) return;

  const messageEl = document.createElement('div');
  messageEl.className = 'message-group';
  messageEl.innerHTML = `
    <div class="avatar md circle" style="background: linear-gradient(135deg, #5865F2, #EB459E);">AI</div>
    <div class="content">
      <div class="header">
        <span class="username" style="color: var(--primary-light);">KLIC AI</span>
        <span class="timestamp">방금</span>
      </div>
      <div class="body ai-response">
        <span class="streaming-cursor"></span>
      </div>
    </div>
  `;

  messageArea.appendChild(messageEl);

  const bodyEl = messageEl.querySelector('.body');
  const cursor = messageEl.querySelector('.streaming-cursor');

  let i = 0;
  const interval = setInterval(() => {
    if (i < message.length) {
      bodyEl.insertBefore(document.createTextNode(message[i]), cursor);
      i++;
      messageArea.scrollTop = messageArea.scrollHeight;
    } else {
      clearInterval(interval);
      cursor.remove();
    }
  }, 20);
}

/* ========================================
   Utility Functions
   ======================================== */
function formatTime(date) {
  const now = new Date();
  const diff = now - date;

  if (diff < 60000) return '방금';
  if (diff < 3600000) return Math.floor(diff / 60000) + '분 전';
  if (diff < 86400000) return Math.floor(diff / 3600000) + '시간 전';
  if (diff < 604800000) return Math.floor(diff / 86400000) + '일 전';

  return date.toLocaleDateString('ko-KR');
}

function copyToClipboard(text) {
  navigator.clipboard.writeText(text).then(() => {
    showToast('클립보드에 복사되었습니다.', 'success');
  });
}

function showToast(message, type = 'info') {
  // Create toast element
  const toast = document.createElement('div');
  toast.className = `toast ${type}`;
  toast.style.cssText = `
    position: fixed;
    bottom: 24px;
    right: 24px;
    padding: 12px 16px;
    background: var(--gray-800);
    border-radius: 8px;
    color: var(--white);
    font-size: 14px;
    z-index: 2000;
    animation: slideUp 0.3s ease;
  `;
  toast.textContent = message;

  document.body.appendChild(toast);

  setTimeout(() => {
    toast.style.animation = 'slideDown 0.3s ease forwards';
    setTimeout(() => toast.remove(), 300);
  }, 3000);
}
