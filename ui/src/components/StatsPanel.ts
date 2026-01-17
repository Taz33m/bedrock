import { GraphStats } from '../types';

export class StatsPanel {
  private container: HTMLElement;

  constructor(container: string) {
    this.container = document.querySelector(container)!;
    // Don't render in constructor - wait for DOM to be ready
  }

  private ensureRendered(): void {
    const statsContainer = this.container.querySelector('#stats-container');
    if (!statsContainer) {
      // Create the stats container if it doesn't exist
      const statsDiv = document.createElement('div');
      statsDiv.id = 'stats-container';
      statsDiv.className = 'structure-summary';
      this.container.appendChild(statsDiv);
      this.render();
    }
  }

  private render(): void {
    const container = this.container.querySelector('#stats-container')!;
    container.innerHTML = `
      <div class="summary-item">
        <span class="summary-label">Entities</span>
        <span class="summary-value" id="entity-count">-</span>
      </div>
      <div class="summary-item">
        <span class="summary-label">Files</span>
        <span class="summary-value" id="file-count">-</span>
      </div>
      <div class="summary-item">
        <span class="summary-label">Symbols</span>
        <span class="summary-value" id="symbol-count">-</span>
      </div>
      <div class="summary-item">
        <span class="summary-label">Relationships</span>
        <span class="summary-value" id="edge-count">-</span>
      </div>
    `;
  }

  updateStats(stats: GraphStats): void {
    this.ensureRendered();
    
    const entityCount = this.container.querySelector('#entity-count')!;
    const fileCount = this.container.querySelector('#file-count')!;
    const symbolCount = this.container.querySelector('#symbol-count')!;
    const edgeCount = this.container.querySelector('#edge-count')!;

    entityCount.textContent = stats.entity_count.toString();
    fileCount.textContent = stats.file_count.toString();
    symbolCount.textContent = stats.symbol_count.toString();
    edgeCount.textContent = stats.edge_count.toString();
  }
}
