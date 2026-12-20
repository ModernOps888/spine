import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'

const spineApiToken = process.env.SPINE_API_TOKEN?.trim()
const gatewayProxy = {
  target: 'http://127.0.0.1:8080',
  ...(spineApiToken ? { headers: { 'X-Spine-Token': spineApiToken } } : {}),
}

export default defineConfig({
  plugins: [
    react(),
    tailwindcss(),
  ],
  server: {
    host: '127.0.0.1',
    port: 3333,
    strictPort: true,
    cors: false,
    proxy: {
      '/v1': gatewayProxy,
      '/api': gatewayProxy,
      '/health': gatewayProxy,
    }
  }
})
