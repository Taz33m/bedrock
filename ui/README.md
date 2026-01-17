# Bedrock UI

TypeScript-based web interface for the Bedrock code intelligence platform.

## Features

- **Interactive Graph Visualization**: D3.js-powered force-directed graph
- **Query Interface**: Natural language queries for code exploration
- **Real-time Statistics**: Live codebase metrics
- **File Upload Support**: Load and analyze saved graph data
- **Responsive Design**: Works on desktop and mobile

## Development

```bash
# Install dependencies
npm install

# Start development server
npm run dev

# Build for production
npm run build

# Preview production build
npm run preview
```

## Usage

1. Start the development server: `npm run dev`
2. Open http://localhost:3000 in your browser
3. Load a graph JSON file or use the sample data
4. Enter queries to explore the codebase:
   - `fn` - Find all functions
   - `class Test` - Find classes named 'Test'
   - `count functions` - Count all functions
   - `main -> parse` - Find call paths

## Architecture

- `src/main.ts` - Application entry point
- `src/components/` - UI components
- `src/types.ts` - TypeScript type definitions
- `index.html` - Main HTML template

## Query Language

The UI supports the same query language as the Python API:

- `fn [name]` - Find functions
- `class [name]` - Find classes
- `struct [name]` - Find structs
- `count [type]` - Count symbols
- `symbol -> target` - Find relationships

## Styling

The UI uses modern CSS with:
- Grid layout for responsive design
- Custom color scheme based on the bedrock brand
- Smooth transitions and hover effects
- Mobile-first responsive breakpoints
