import { GraphVisualization } from './components/GraphVisualization';
import { QueryInterface } from './components/QueryInterface';
import { GraphData, QueryResult } from './types';

export class BedrockUI {
  private graphViz: GraphVisualization;
  private queryInterface: QueryInterface;
  private currentData: GraphData | null = null;
  private filteredData: GraphData | null = null;
  private currentFilter: string = 'all';

  constructor() {
    // Initialize components first
    this.graphViz = new GraphVisualization('#graph-container');
    this.queryInterface = new QueryInterface('.panel', this.handleQuery.bind(this));
    // StatsPanel is now integrated into the left panel
    
    // Then setup and load data
    this.setupEventListeners();
    this.setupToggles();
    this.setupFilters();
    this.setupGraphControls();
    this.loadDefaultData();
    
    // Set graph size after DOM is ready
    setTimeout(() => {
      const container = document.querySelector('#graph-container')!;
      const rect = container.getBoundingClientRect();
      this.graphViz.updateSize(rect.width, rect.height);
    }, 100);
  }

  private setupToggles(): void {
    // Panel toggles
    const toggleHeaders = document.querySelectorAll('.toggle-header');
    toggleHeaders.forEach(header => {
      header.addEventListener('click', () => {
        const target = header.getAttribute('data-target')!;
        const content = document.getElementById(target)!;
        const icon = header.querySelector('.toggle-icon')!;
        
        content.classList.toggle('expanded');
        icon.classList.toggle('expanded');
      });
    });

    // Master toggles
    const toggleAll = document.getElementById('toggle-all');
    const toggleStats = document.getElementById('toggle-stats');
    
    if (toggleAll) {
      toggleAll.addEventListener('click', () => {
        const allContents = document.querySelectorAll('.toggle-content');
        const allIcons = document.querySelectorAll('.toggle-icon');
        const isExpanded = allContents[0]?.classList.contains('expanded');
        
        allContents.forEach(content => {
          if (isExpanded) {
            content.classList.remove('expanded');
          } else {
            content.classList.add('expanded');
          }
        });
        
        allIcons.forEach(icon => {
          if (isExpanded) {
            icon.classList.remove('expanded');
            icon.textContent = '▶';
          } else {
            icon.classList.add('expanded');
            icon.textContent = '▼';
          }
        });
      });
    }

    if (toggleStats) {
      toggleStats.addEventListener('click', () => {
        const statsContents = document.querySelectorAll('#stats-panel .toggle-content');
        const statsIcons = document.querySelectorAll('#stats-panel .toggle-icon');
        
        statsContents.forEach(content => {
          content.classList.toggle('expanded');
        });
        
        statsIcons.forEach(icon => {
          icon.classList.toggle('expanded');
          icon.textContent = icon.classList.contains('expanded') ? '▼' : '▶';
        });
      });
    }
  }

  private setupFilters(): void {
    const chips = document.querySelectorAll('.chip');
    chips.forEach(chip => {
      chip.addEventListener('click', () => {
        // Remove active from all chips
        chips.forEach(c => c.classList.remove('active'));
        // Add active to clicked chip
        chip.classList.add('active');
        
        const filter = chip.getAttribute('data-filter')!;
        this.currentFilter = filter;
        this.applyFilter();
      });
    });
  }

  private setupGraphControls(): void {
    const zoomIn = document.getElementById('zoom-in');
    const zoomOut = document.getElementById('zoom-out');
    const resetView = document.getElementById('reset-view');
    
    if (zoomIn) {
      zoomIn.addEventListener('click', () => {
        this.graphViz.zoomIn();
      });
    }
    
    if (zoomOut) {
      zoomOut.addEventListener('click', () => {
        this.graphViz.zoomOut();
      });
    }
    
    if (resetView) {
      resetView.addEventListener('click', () => {
        this.graphViz.resetView();
      });
    }
  }

  private applyFilter(): void {
    if (!this.currentData) return;
    
    if (this.currentFilter === 'all') {
      this.filteredData = this.currentData;
    } else {
      this.filteredData = {
        nodes: this.currentData.nodes.filter(node => {
          if (this.currentFilter === 'public') {
            return node.visibility === 'public';
          } else if (this.currentFilter === 'private') {
            return node.visibility === 'private';
          } else {
            return node.kind === this.currentFilter;
          }
        }),
        edges: this.currentData.edges
      };
    }
    
    this.graphViz.render(this.filteredData);
  }

  private setupEventListeners(): void {
    // Handle window resize
    window.addEventListener('resize', () => {
      const container = document.querySelector('#graph-container')!;
      const rect = container.getBoundingClientRect();
      this.graphViz.updateSize(rect.width, rect.height);
    });

    // Handle file upload
    const fileInput = document.querySelector('#file-input') as HTMLInputElement;
    fileInput.addEventListener('change', this.handleFileUpload.bind(this));

    // Handle query examples click
    const queryExamples = document.querySelectorAll('.query-example');
    queryExamples.forEach(example => {
      example.addEventListener('click', () => {
        const queryText = example.querySelector('.query-text')?.textContent;
        if (queryText) {
          const queryInput = document.getElementById('query-input') as HTMLInputElement;
          queryInput.value = queryText;
          queryInput.dispatchEvent(new Event('input'));
        }
      });
    });

    // Setup drag and drop
    this.setupDragAndDrop();
  }

  private setupDragAndDrop(): void {
    const dropZone = document.getElementById('drop-zone');
    const fileInput = document.querySelector('#file-input') as HTMLInputElement;

    if (!dropZone || !fileInput) return;

    // Click to browse
    dropZone.addEventListener('click', () => {
      fileInput.click();
    });

    // Drag over
    dropZone.addEventListener('dragover', (e) => {
      e.preventDefault();
      dropZone.classList.add('dragover');
    });

    // Drag leave
    dropZone.addEventListener('dragleave', () => {
      dropZone.classList.remove('dragover');
    });

    // Drop
    dropZone.addEventListener('drop', (e) => {
      e.preventDefault();
      dropZone.classList.remove('dragover');
      
      const files = e.dataTransfer?.files;
      if (files && files.length > 0) {
        fileInput.files = files;
        this.handleFileUpload({ target: fileInput } as unknown as Event);
      }
    });
  }

  private async handleQuery(query: string): Promise<void> {
    console.log('🔍 Query received:', query);
    
    if (!this.currentData) {
      console.log('❌ No data loaded for query');
      this.queryInterface.displayResults([{
        type: 'other',
        data: { message: 'no data loaded' }
      }]);
      return;
    }

    console.log('📊 Querying', this.currentData.nodes.length, 'nodes and', this.currentData.edges.length, 'edges');

    try {
      // Send query to API
      const response = await fetch('/api/query', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          query: query,
          graph_data: {
            symbols: this.currentData.nodes.map(node => ({
              name: node.name,
              kind: node.kind,
              visibility: node.visibility,
              file_path: node.file_path,
              line: node.line
            })),
            edges: this.currentData.edges
          }
        })
      });

      if (!response.ok) {
        throw new Error(`Query failed: ${response.statusText}`);
      }

      const result = await response.json();
      console.log('📤 API returned', result.results.length, 'results');

      if (result.success) {
        // Convert API results to internal format
        const internalResults: QueryResult[] = result.results.map((item: any) => ({
          type: item.type,
          data: item.data
        }));

        this.queryInterface.displayResults(internalResults);
      } else {
        throw new Error(result.message || 'Query failed');
      }

    } catch (error) {
      console.error('❌ Query error:', error);
      this.queryInterface.displayResults([{
        type: 'other',
        data: { error: `Query failed: ${error}` }
      }]);
    }
  }

  private async handleFileUpload(event: Event): Promise<void> {
    const fileInput = event.target as HTMLInputElement;
    const file = fileInput.files?.[0];
    
    if (!file) return;

    console.log('📁 File selected:', file.name, 'Type:', file.type);

    // Check file extension and provide guidance
    const extension = file.name.split('.').pop()?.toLowerCase();
    
    if (['rs', 'py', 'ts', 'js', 'java', 'cpp', 'c', 'go'].includes(extension || '')) {
      // This is a source code file - upload to API for indexing
      await this.uploadAndIndexFile(file);
      return;
    }

    if (extension !== 'json') {
      this.queryInterface.displayResults([{
        type: 'other',
        data: { error: `Unsupported file type: .${extension}. Please load a JSON index file or source code file.` }
      }]);
      return;
    }

    // Handle JSON index files
    await this.loadJsonFile(file);
  }

  private async uploadAndIndexFile(file: File): Promise<void> {
    console.log('🔄 Uploading source file for indexing...');
    
    try {
      const formData = new FormData();
      formData.append('file', file);
      
      const response = await fetch('/api/upload', {
        method: 'POST',
        body: formData
      });
      
      if (!response.ok) {
        throw new Error(`Upload failed: ${response.statusText}`);
      }
      
      const result = await response.json();
      console.log('✅ File indexed successfully:', result);
      
      if (result.success && result.graph_data) {
        // Convert API response to internal format
        const data: GraphData = {
          nodes: result.graph_data.symbols.map((symbol: any, index: number) => ({
            ...symbol,
            id: index.toString()
          })),
          edges: result.graph_data.edges
        };
        
        this.currentData = data;
        this.filteredData = data;
        this.graphViz.render(data);
        
        // Update details and query examples
        this.updateDetails();
        this.updateQueryExamples();
        
        // Show success message
        this.queryInterface.displayResults([{
          type: 'other',
          data: { 
            message: `✅ Successfully indexed ${result.stats?.symbol_count || 0} symbols from ${result.stats?.file_count || 1} file(s)`
          }
        }]);
        
        console.log('📊 Indexing stats:', result.stats);
      } else {
        throw new Error(result.message || 'Indexing failed');
      }
      
    } catch (error) {
      console.error('❌ Upload/indexing failed:', error);
      this.queryInterface.displayResults([{
        type: 'other',
        data: { error: `Failed to index file: ${error}` }
      }]);
    }
  }

  private async loadJsonFile(file: File): Promise<void> {
    console.log('📊 Loading JSON index file...');
    
    try {
      const text = await file.text();
      const parsed = JSON.parse(text);
      
      // Convert to internal format
      const data: GraphData = {
        nodes: (parsed.symbols || []).map((symbol: any, index: number) => ({
          ...symbol,
          id: index.toString()
        })),
        edges: (parsed.edges || []).map((edge: any) => ({
          source: edge.source || edge.name,
          target: edge.target,
          kind: edge.kind
        }))
      };
      
      // Validate data
      if (!data.nodes || !Array.isArray(data.nodes)) {
        throw new Error('Missing symbols array in JSON');
      }
      
      if (!data.edges || !Array.isArray(data.edges)) {
        throw new Error('Missing edges array in JSON');
      }
      
      this.currentData = data;
      this.filteredData = data;
      this.graphViz.render(data);
      
      this.updateDetails();
      this.updateQueryExamples();
      this.queryInterface.clearResults();
      
      console.log('✅ JSON file loaded successfully');
      
    } catch (error) {
      console.error('❌ Failed to load JSON file:', error);
      this.queryInterface.displayResults([{
        type: 'other',
        data: { error: `Failed to load JSON: ${error}` }
      }]);
    }
  }

  private loadDefaultData(): void {
    console.log('Loading bedrock data...');
    
    // Load the actual bedrock graph data directly
    const bedrockData = {
      "symbols": [
        {"name": "SymbolResolver", "kind": "struct", "visibility": "public", "file_path": "src/symbol.rs", "line": 9},
        {"name": "new", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 18},
        {"name": "build_maps", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 26},
        {"name": "find_imported_modules", "kind": "function", "visibility": "private", "file_path": "src/symbol.rs", "line": 45},
        {"name": "resolve_symbol", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 54},
        {"name": "find_references", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 105},
        {"name": "find_called_symbols", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 114},
        {"name": "is_public_api", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 123},
        {"name": "get_public_api", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 132},
        {"name": "analyze_dependencies", "kind": "function", "visibility": "public", "file_path": "src/symbol.rs", "line": 145},
        {"name": "new", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 25},
        {"name": "next_entity_id", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 33},
        {"name": "add_entity", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 44},
        {"name": "add_edge", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 58},
        {"name": "get_entity", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 71},
        {"name": "entities", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 77},
        {"name": "files", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 82},
        {"name": "symbols", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 87},
        {"name": "find_symbols_by_name", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 92},
        {"name": "get_symbols_in_file", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 99},
        {"name": "outgoing_edges", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 107},
        {"name": "incoming_edges", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 119},
        {"name": "stats", "kind": "function", "visibility": "public", "file_path": "src/graph.rs", "line": 131},
        {"name": "new", "kind": "function", "visibility": "public", "file_path": "src/indexer.rs", "line": 20},
        {"name": "with_cache", "kind": "function", "visibility": "public", "file_path": "src/indexer.rs", "line": 27},
        {"name": "index_directory", "kind": "function", "visibility": "public", "file_path": "src/indexer.rs", "line": 32},
        {"name": "collect_files", "kind": "function", "visibility": "private", "file_path": "src/indexer.rs", "line": 67},
        {"name": "process_file", "kind": "function", "visibility": "private", "file_path": "src/indexer.rs", "line": 105},
        {"name": "compute_file_hash", "kind": "function", "visibility": "private", "file_path": "src/indexer.rs", "line": 128},
        {"name": "graph", "kind": "function", "visibility": "public", "file_path": "src/indexer.rs", "line": 143},
        {"name": "into_graph", "kind": "function", "visibility": "public", "file_path": "src/indexer.rs", "line": 148},
        {"name": "file_changed", "kind": "function", "visibility": "public", "file_path": "src/indexer.rs", "line": 153},
        {"name": "incremental_update", "kind": "function", "visibility": "public", "file_path": "src/indexer.rs", "line": 162},
        {"name": "new", "kind": "function", "visibility": "public", "file_path": "src/parser.rs", "line": 24},
        {"name": "parse_file", "kind": "function", "visibility": "public", "file_path": "src/parser.rs", "line": 49},
        {"name": "extract_rust_symbols", "kind": "function", "visibility": "private", "file_path": "src/parser.rs", "line": 68},
        {"name": "extract_python_symbols", "kind": "function", "visibility": "private", "file_path": "src/parser.rs", "line": 132},
        {"name": "extract_typescript_symbols", "kind": "function", "visibility": "private", "file_path": "src/parser.rs", "line": 175},
        {"name": "walk_tree", "kind": "function", "visibility": "private", "file_path": "src/parser.rs", "line": 232},
        {"name": "extract_visibility", "kind": "function", "visibility": "private", "file_path": "src/parser.rs", "line": 248},
        {"name": "node_to_span", "kind": "function", "visibility": "private", "file_path": "src/parser.rs", "line": 254},
        {"name": "node_text", "kind": "function", "visibility": "private", "file_path": "src/parser.rs", "line": 268},
        {"name": "extract_signature", "kind": "function", "visibility": "private", "file_path": "src/parser.rs", "line": 273},
        {"name": "new", "kind": "function", "visibility": "public", "file_path": "src/query.rs", "line": 9},
        {"name": "execute", "kind": "function", "visibility": "public", "file_path": "src/query.rs", "line": 18},
        {"name": "parse_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 23},
        {"name": "parse_function_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 34},
        {"name": "parse_struct_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 44},
        {"name": "parse_class_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 52},
        {"name": "parse_path_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 60},
        {"name": "parse_count_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 68},
        {"name": "execute_parsed_query", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 76},
        {"name": "search_symbols", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 81},
        {"name": "search_functions_with_constraint", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 95},
        {"name": "find_call_paths", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 109},
        {"name": "count_pattern", "kind": "function", "visibility": "private", "file_path": "src/query.rs", "line": 123},
        {"name": "index_codebase", "kind": "function", "visibility": "public", "file_path": "src/lib.rs", "line": 8},
        {"name": "execute_query", "kind": "function", "visibility": "public", "file_path": "src/lib.rs", "line": 13},
        {"name": "index_codebase", "kind": "function", "visibility": "public", "file_path": "src/bin/bedrock.rs", "line": 8}
      ]
    };

    console.log('Bedrock data loaded:', bedrockData.symbols.length, 'symbols');

    // Convert bedrock graph format to UI format
    const graphData: GraphData = {
      nodes: bedrockData.symbols.map((symbol: any, index: number) => ({
        id: index.toString(),
        name: symbol.name,
        kind: symbol.kind,
        visibility: symbol.visibility,
        file_path: symbol.file_path,
        line: symbol.line
      })),
      edges: [
        // Add some mock relationships to demonstrate connections
        { source: '0', target: '1', kind: 'contains' },  // SymbolResolver -> new
        { source: '0', target: '2', kind: 'contains' },  // SymbolResolver -> build_maps
        { source: '0', target: '3', kind: 'contains' },  // SymbolResolver -> find_imported_modules
        { source: '11', target: '12', kind: 'contains' }, // Graph new -> next_entity_id
        { source: '11', target: '13', kind: 'contains' }, // Graph new -> add_entity
        { source: '11', target: '14', kind: 'contains' }, // Graph new -> add_edge
        { source: '20', target: '21', kind: 'contains' }, // Indexer new -> with_cache
        { source: '20', target: '22', kind: 'contains' }, // Indexer new -> index_directory
        { source: '25', target: '26', kind: 'contains' }, // Parser new -> parse_file
        { source: '35', target: '36', kind: 'contains' }, // Query new -> execute
        { source: '1', target: '2', kind: 'calls' },     // new -> build_maps
        { source: '2', target: '3', kind: 'calls' },     // build_maps -> find_imported_modules
        { source: '3', target: '4', kind: 'calls' },     // find_imported_modules -> resolve_symbol
        { source: '12', target: '13', kind: 'calls' },    // next_entity_id -> add_entity
        { source: '13', target: '14', kind: 'calls' },    // add_entity -> add_edge
        { source: '21', target: '22', kind: 'calls' },    // with_cache -> index_directory
        { source: '22', target: '23', kind: 'calls' },    // index_directory -> collect_files
        { source: '26', target: '27', kind: 'calls' },    // parse_file -> extract_rust_symbols
        { source: '36', target: '37', kind: 'calls' },    // execute -> parse_query
        { source: '37', target: '38', kind: 'calls' },    // parse_query -> parse_function_query
      ]
    };

    console.log('Graph data created:', graphData.nodes.length, 'nodes');

    this.currentData = graphData;
    this.filteredData = graphData;
    this.graphViz.render(graphData);
    
    // Update additional details
    this.updateDetails();
  }

  private updateQueryExamples(): void {
    console.log('🔄 Updating query examples based on loaded data');
    
    if (!this.currentData) {
      console.log('❌ No current data for query examples');
      return;
    }
    
    const examplesContainer = document.querySelector('.query-examples');
    if (!examplesContainer) {
      console.log('❌ Query examples container not found');
      return;
    }
    
    // Get unique symbol kinds
    const kinds = Array.from(new Set(this.currentData.nodes.map(n => n.kind)));
    console.log('📋 Found symbol kinds:', kinds);
    
    // Get some interesting symbol names
    const interestingSymbols = this.currentData.nodes
      .filter(n => n.name.length > 3 && n.name.length < 15)
      .slice(0, 3);
    console.log('🎯 Selected interesting symbols:', interestingSymbols.map(s => s.name));
    
    // Generate examples based on actual data
    const examples = [];
    
    // Add count examples
    if (kinds.length > 0) {
      examples.push({
        text: `count ${kinds[0]}s`,
        tooltip: `Count all ${kinds[0]}s`
      });
      console.log('📊 Added count example:', `count ${kinds[0]}s`);
    }
    
    // Add kind-specific examples
    kinds.slice(0, 2).forEach(kind => {
      examples.push({
        text: kind,
        tooltip: `Find all ${kind}s`
      });
      console.log('🔍 Added kind example:', kind);
    });
    
    // Add specific symbol examples
    interestingSymbols.forEach(symbol => {
      examples.push({
        text: symbol.name,
        tooltip: `Find ${symbol.kind} '${symbol.name}'`
      });
      console.log('🎯 Added symbol example:', symbol.name);
    });
    
    console.log('✨ Generated', examples.length, 'query examples');
    
    // Update the HTML
    examplesContainer.innerHTML = examples.map(example => `
      <div class="query-example" title="${example.tooltip}">
        <span class="query-icon">?</span>
        <span class="query-text">${example.text}</span>
      </div>
    `).join('');
    
    console.log('🎨 Updated query examples HTML');
    
    // Re-attach click handlers
    const queryExamples = document.querySelectorAll('.query-example');
    queryExamples.forEach(example => {
      example.addEventListener('click', () => {
        const queryText = example.querySelector('.query-text')?.textContent;
        if (queryText) {
          console.log('🖱️ Query example clicked:', queryText);
          const queryInput = document.getElementById('query-input') as HTMLInputElement;
          queryInput.value = queryText;
          queryInput.dispatchEvent(new Event('input'));
        }
      });
    });
    
    console.log('🔗 Reattached click handlers to', queryExamples.length, 'examples');
  }

  private updateDetails(): void {
    // Update entity count
    const entityCount = document.getElementById('entity-count');
    if (entityCount && this.currentData) {
      entityCount.textContent = (this.currentData.nodes.length + this.currentData.edges.length).toString();
    }
    
    // Update file list
    const fileList = document.getElementById('file-list');
    if (fileList && this.currentData) {
      const files = Array.from(new Set(this.currentData.nodes.map((n: any) => n.file_path)));
      fileList.textContent = files.length.toString();
    }
    
    // Update languages
    const langList = document.getElementById('lang-list');
    if (langList && this.currentData) {
      const languages = Array.from(new Set(this.currentData.nodes.map((n: any) => 
        n.file_path.split('.').pop() || 'unknown'
      )));
      langList.textContent = languages.join(', ');
    }
    
    // Update most common type
    const commonType = document.getElementById('common-type');
    if (commonType && this.currentData) {
      const typeCounts: Record<string, number> = {};
      this.currentData.nodes.forEach((node: any) => {
        typeCounts[node.kind] = (typeCounts[node.kind] || 0) + 1;
      });
      
      const mostCommon = Object.entries(typeCounts).reduce((a, b) => a[1] > b[1] ? a : b);
      commonType.textContent = `${mostCommon[0]} (${mostCommon[1]})`;
    }
    
    // Add relationship info
    const relationshipsElement = document.getElementById('relationships-info');
    if (relationshipsElement && this.currentData) {
      const edgeTypes: Record<string, number> = {};
      this.currentData.edges.forEach((edge: any) => {
        edgeTypes[edge.kind] = (edgeTypes[edge.kind] || 0) + 1;
      });
      
      const relationshipInfo = Object.entries(edgeTypes)
        .map(([type, count]) => `${type}: ${count}`)
        .join(', ');
      
      relationshipsElement.textContent = relationshipInfo || 'none';
    }
  }
}

// Initialize the application when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
  new BedrockUI();
});
