import { defineConfig } from 'vite'

export default defineConfig({
  build: {
    lib: {
      entry: 'src/main.ts',
      name: 'BedrockUI',
      fileName: (format) => `bedrock-ui.${format}.js`
    },
    rollupOptions: {
      external: ['d3'],
      output: {
        globals: {
          d3: 'd3'
        }
      }
    }
  },
  server: {
    port: 3000,
    open: true
  }
})
