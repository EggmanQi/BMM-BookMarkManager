// BMM HTTP 服务器配置
// Tauri 应用启动时会在此端口监听删除请求

const BMM_CONFIG = {
  SERVER_HOST: 'http://localhost',
  SERVER_PORT: 37521,
  
  get SERVER_URL() {
    return `${this.SERVER_HOST}:${this.SERVER_PORT}`;
  },
  
  get DELETE_ENDPOINT() {
    return `${this.SERVER_URL}/delete`;
  },
  
  get STATUS_ENDPOINT() {
    return `${this.SERVER_URL}/status`;
  }
};

// 导出配置
if (typeof module !== 'undefined' && module.exports) {
  module.exports = BMM_CONFIG;
}
