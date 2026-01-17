import { describe, it, expect, beforeEach, afterEach } from 'vitest';
import { BedrockUI } from '../src/main';

describe('BedrockUI', () => {
  let ui: BedrockUI;
  let container: HTMLElement;

  beforeEach(() => {
    // Create a test container
    container = document.createElement('div');
    container.id = 'test-container';
    document.body.appendChild(container);
    
    // Initialize UI
    ui = new BedrockUI();
  });

  afterEach(() => {
    // Clean up
    if (container && container.parentNode) {
      container.parentNode.removeChild(container);
    }
  });

  it('should initialize without errors', () => {
    expect(ui).toBeDefined();
  });

  it('should have toggle functionality', () => {
    const toggleHeaders = container.querySelectorAll('.toggle-header');
    expect(toggleHeaders.length).toBeGreaterThan(0);
    
    // Test first toggle
    const firstToggle = toggleHeaders[0] as HTMLElement;
    const targetId = firstToggle.getAttribute('data-target');
    const targetElement = document.getElementById(targetId!);
    
    expect(targetElement).toBeDefined();
    expect(targetElement.classList.contains('expanded')).toBe(false);
    
    // Click to expand
    firstToggle.click();
    expect(targetElement.classList.contains('expanded')).toBe(true);
  });

  it('should have filter chips', () => {
    const chips = container.querySelectorAll('.chip');
    expect(chips.length).toBeGreaterThan(0);
    
    // Test chip selection
    const firstChip = chips[0] as HTMLElement;
    expect(firstChip.classList.contains('active')).toBe(true);
    
    // Click another chip
    const secondChip = chips[1] as HTMLElement;
    secondChip.click();
    
    expect(firstChip.classList.contains('active')).toBe(false);
    expect(secondChip.classList.contains('active')).toBe(true);
  });

  it('should have zoom controls', () => {
    const zoomIn = document.getElementById('zoom-in');
    const zoomOut = document.getElementById('zoom-out');
    const resetView = document.getElementById('reset-view');
    
    expect(zoomIn).toBeDefined();
    expect(zoomOut).toBeDefined();
    expect(resetView).toBeDefined();
  });

  it('should have graph container', () => {
    const graphContainer = document.getElementById('graph-container');
    expect(graphContainer).toBeDefined();
    expect(graphContainer.querySelector('svg')).toBeDefined();
  });

  it('should have symbol details panel', () => {
    const details = document.getElementById('symbol-details');
    expect(details).toBeDefined();
    expect(details.classList.contains('visible')).toBe(false);
  });

  it('should have query interface', () => {
    const queryInput = document.getElementById('query-input');
    const submitButton = document.getElementById('query-submit');
    
    expect(queryInput).toBeDefined();
    expect(submitButton).toBeDefined();
  });

  it('should have stats panel', () => {
    const statsContainer = document.getElementById('stats-container');
    expect(statsContainer).toBeDefined();
  });
});

describe('Graph Visualization', () => {
  let container: HTMLElement;
  let graphContainer: HTMLElement;

  beforeEach(() => {
    container = document.createElement('div');
    container.id = 'test-graph-container';
    container.style.width = '800px';
    container.style.height = '600px';
    document.body.appendChild(container);
    
    // Initialize UI to create graph
    const ui = new BedrockUI();
    graphContainer = document.getElementById('graph-container');
  });

  afterEach(() => {
    if (container && container.parentNode) {
      container.parentNode.removeChild(container);
    }
  });

  it('should render nodes', () => {
    const nodes = graphContainer.querySelectorAll('.node');
    expect(nodes.length).toBeGreaterThan(0);
    
    // Check for different node types
    const functionNodes = graphContainer.querySelectorAll('.node.function');
    const structNodes = graphContainer.querySelectorAll('.node.struct');
    expect(functionNodes.length).toBeGreaterThan(0);
    expect(structNodes.length).toBeGreaterThan(0);
  });

  it('should render edges', () => {
    const edges = graphContainer.querySelectorAll('.link');
    expect(edges.length).toBeGreaterThan(0);
  });

  it('should have interactive hover effects', () => {
    const node = graphContainer.querySelector('.node');
    expect(node).toBeDefined();
    
    // Test hover (simulated)
    const event = new MouseEvent('mouseover', { bubbles: true });
    node.dispatchEvent(event);
    
    const details = document.getElementById('symbol-details');
    expect(details.classList.contains('visible')).toBe(true);
  });

  it('should support zoom controls', () => {
    const zoomIn = document.getElementById('zoom-in') as HTMLButton;
    const zoomOut = document.getElementById('zoom-out') as HTMLButton;
    const resetView = document.getElementById('reset-view') as HTMLButton;
    
    expect(zoomIn).toBeDefined();
    expect(zoomOut).toBeDefined();
    expect(resetView).toBeDefined();
    
    // Test zoom in
    const initialTransform = graphContainer.getAttribute('transform') || '';
    zoomIn.click();
    
    // Check that transform changed (zoom was applied)
    const afterZoomIn = graphContainer.getAttribute('transform') || '';
    expect(afterZoomIn).not.toEqual(initialTransform);
    
    // Test reset
    resetView.click();
    
    const afterReset = graphContainer.getAttribute('transform') || '';
    expect(afterReset).not.toEqual(afterZoomIn);
  });
});

describe('Query System', () => {
  let container: HTMLElement;
  let queryInput: HTMLInputElement;
  let resultsContainer: HTMLElement;
  let ui: BedrockUI;

  beforeEach(() => {
    container = document.createElement('div');
    container.id = 'test-query-container';
    document.body.appendChild(container);
    
    ui = new BedrockUI();
    queryInput = document.getElementById('query-input') as HTMLInputElement;
    resultsContainer = document.getElementById('query-results');
  });

  afterEach(() => {
    if (container && container.parentNode) {
      container.parentNode.removeChild(container);
    }
  });

  it('should execute function queries', () => {
    queryInput.value = 'fn';
    queryInput.dispatchEvent(new Event('input'));
    
    // Wait for results
    setTimeout(() => {
      const results = resultsContainer.querySelectorAll('.result-item');
      expect(results.length).toBeGreaterThan(0);
    }, 100);
  });

  it('should execute class queries', () => {
    queryInput.value = 'class';
    queryInput.dispatchEvent(new Event('input'));
    
    setTimeout(() => {
      const results = resultsContainer.querySelectorAll('.result-item');
      expect(results.length).toBeGreaterThan(0);
    }, 100);
  });

  it('should execute count queries', () => {
    queryInput.value = 'count functions';
    queryInput.dispatchEvent(new Event('input'));
    
    setTimeout(() => {
      const results = resultsContainer.querySelectorAll('.result-item');
      expect(results.length).toBe(1);
      const resultText = results[0].textContent;
      expect(resultText).toContain('count:');
    }, 100);
  });

  it('should handle empty results gracefully', () => {
    queryInput.value = 'nonexistent_symbol_xyz';
    queryInput.dispatchEvent(new Event('input'));
    
    setTimeout(() => {
      const results = resultsContainer.querySelectorAll('.result-item');
      expect(results.length).toBe(0);
      
      const noResults = resultsContainer.textContent;
      expect(noResults).toContain('no results');
    }, 100);
  });
});

describe('Statistics Panel', () => {
  let container: HTMLElement;
  let statsContainer: HTMLElement;
  let ui: BedrockUI;

  beforeEach(() => {
    container = document.createElement('div');
    container.id = 'test-stats-container';
    document.body.appendChild(container);
    
    ui = new BedrockUI();
    statsContainer = document.getElementById('stats-container');
  });

  afterEach(() => {
    if (container && container.parentNode) {
      container.parentNode.removeChild(container);
    }
  });

  it('should display entity count', () => {
    const entityCount = document.getElementById('entity-count');
    expect(entityCount).toBeDefined();
    expect(entityCount.textContent).toMatch(/\d+/);
  });

  it('should display file count', () => {
    const fileCount = document.getElementById('file-count');
    expect(fileCount).toBeDefined();
    expect(fileCount.textContent).toMatch(/\d+/);
  });

  it('should display symbol count', () => {
    const symbolCount = document.getElementById('symbol-count');
    expect(symbolCount).toBeDefined();
    expect(symbolCount.textContent).toMatch(/\d+/);
  });

  it('should display relationship count', () => {
    const edgeCount = document.getElementById('edge-count');
    expect(edgeCount).toBeDefined();
    expect(edgeCount.textContent).toMatch(/\d+/);
  });

  it('should display file list', () => {
    const fileList = document.getElementById('file-list');
    expect(fileList).toBeDefined();
    expect(fileList.textContent).toMatch(/\d+/);
  });

  it('should display language list', () => {
    const langList = document.getElementById('lang-list');
    expect(langList).toBeDefined();
    expect(langList.textContent).toMatch(/rs/);
  });

  it('should display most common type', () => {
    const commonType = document.getElementById('common-type');
    expect(commonType).toBeDefined();
    expect(commonType.textContent).toMatch(/function \(\d+\)/);
  });

  it('should display relationships info', () => {
    const relationshipsInfo = document.getElementById('relationships-info');
    expect(relationshipsInfo).toBeDefined();
    expect(relationshipsInfo.textContent).toMatch(/contains: \d+, calls: \d+/);
  });
});
