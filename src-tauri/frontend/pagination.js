/**
 * 分页工具类
 */
class Pagination {
  constructor(options = {}) {
    this.currentPage = 1;
    this.pageSize = options.pageSize || 25;
    this.pageSizeOptions = options.pageSizeOptions || [10, 25, 50, 100];
    this.onPageChange = options.onPageChange || (() => {});
    this.onPageSizeChange = options.onPageSizeChange || (() => {});
  }

  /**
   * 分页数据
   * @param {Array} data - 原始数据
   * @returns {Array} - 当前页数据
   */
  paginate(data) {
    const start = (this.currentPage - 1) * this.pageSize;
    const end = start + this.pageSize;
    return data.slice(start, end);
  }

  /**
   * 获取总页数
   * @param {number} totalItems - 总条目数
   * @returns {number}
   */
  getTotalPages(totalItems) {
    return Math.ceil(totalItems / this.pageSize);
  }

  /**
   * 生成分页按钮数组
   * @param {number} totalPages - 总页数
   * @returns {Array} - 页码数组
   */
  getPageNumbers(totalPages) {
    if (totalPages <= 7) {
      // 总页数 <= 7，显示全部
      return Array.from({ length: totalPages }, (_, i) => i + 1);
    }

    const current = this.currentPage;
    const pages = [];

    // 始终显示第一页
    pages.push(1);

    if (current <= 4) {
      // 当前页靠前
      pages.push(2, 3, 4, 5, '...', totalPages);
    } else if (current >= totalPages - 3) {
      // 当前页靠后
      pages.push('...', totalPages - 4, totalPages - 3, totalPages - 2, totalPages - 1, totalPages);
    } else {
      // 当前页在中间
      pages.push('...', current - 1, current, current + 1, '...', totalPages);
    }

    return pages;
  }

  /**
   * 渲染分页组件
   * @param {number} totalItems - 总条目数
   * @returns {string} - HTML 字符串
   */
  render(totalItems) {
    if (totalItems === 0) {
      return '';
    }

    const totalPages = this.getTotalPages(totalItems);
    if (totalPages === 1 && this.pageSizeOptions.length === 1) {
      // 只有一页且没有页大小选项，不显示分页
      return '';
    }

    const pageNumbers = this.getPageNumbers(totalPages);
    const start = (this.currentPage - 1) * this.pageSize + 1;
    const end = Math.min(this.currentPage * this.pageSize, totalItems);

    let html = '<div class="pagination">';

    // 上一页按钮
    html += `<button class="pagination-button" ${this.currentPage === 1 ? 'disabled' : ''} data-action="prev">‹</button>`;

    // 页码按钮
    pageNumbers.forEach(page => {
      if (page === '...') {
        html += '<span class="pagination-button" disabled>…</span>';
      } else {
        const isActive = page === this.currentPage;
        html += `<button class="pagination-button ${isActive ? 'active' : ''}" data-page="${page}">${page}</button>`;
      }
    });

    // 下一页按钮
    html += `<button class="pagination-button" ${this.currentPage === totalPages ? 'disabled' : ''} data-action="next">›</button>`;

    // 信息文本
    html += `<span class="pagination-info">${start}-${end} / 共 ${totalItems} 条</span>`;

    // 每页条数选择（如果有多个选项）
    if (this.pageSizeOptions.length > 1) {
      html += '<select class="pagination-size-select">';
      this.pageSizeOptions.forEach(size => {
        const selected = size === this.pageSize ? 'selected' : '';
        html += `<option value="${size}" ${selected}>${size} 条/页</option>`;
      });
      html += '</select>';
    }

    html += '</div>';

    return html;
  }

  /**
   * 绑定事件监听
   * @param {HTMLElement} container - 容器元素
   */
  bindEvents(container) {
    // 页码点击
    container.querySelectorAll('.pagination-button[data-page]').forEach(btn => {
      btn.addEventListener('click', () => {
        const page = parseInt(btn.dataset.page);
        this.goToPage(page);
      });
    });

    // 上一页/下一页
    container.querySelectorAll('.pagination-button[data-action]').forEach(btn => {
      btn.addEventListener('click', () => {
        const action = btn.dataset.action;
        if (action === 'prev') {
          this.prevPage();
        } else if (action === 'next') {
          this.nextPage();
        }
      });
    });

    // 每页条数选择
    const sizeSelect = container.querySelector('.pagination-size-select');
    if (sizeSelect) {
      sizeSelect.addEventListener('change', (e) => {
        this.setPageSize(parseInt(e.target.value));
      });
    }
  }

  /**
   * 跳转到指定页
   * @param {number} page
   */
  goToPage(page) {
    this.currentPage = page;
    this.onPageChange(page);
  }

  /**
   * 上一页
   */
  prevPage() {
    if (this.currentPage > 1) {
      this.goToPage(this.currentPage - 1);
    }
  }

  /**
   * 下一页
   */
  nextPage() {
    const totalPages = this.getTotalPages(this.totalItems);
    if (this.currentPage < totalPages) {
      this.goToPage(this.currentPage + 1);
    }
  }

  /**
   * 设置每页条数
   * @param {number} size
   */
  setPageSize(size) {
    this.pageSize = size;
    this.currentPage = 1; // 重置到第一页
    this.onPageSizeChange(size);
  }

  /**
   * 重置到第一页
   */
  reset() {
    this.currentPage = 1;
  }
}
