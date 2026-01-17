import { QueryResult } from '../types';

export class QueryInterface {
  private container: HTMLElement;
  private onQuery: (query: string) => void;

  constructor(container: string, onQuery: (query: string) => void) {
    this.container = document.querySelector(container)!;
    this.onQuery = onQuery;
    this.render();
  }

  private render(): void {
    // Component is rendered in HTML - just set up event listeners
    this.setupEventListeners();
  }

  private setupEventListeners(): void {
    const input = this.container.querySelector('#query-input') as HTMLInputElement;
    const submit = this.container.querySelector('#query-submit') as HTMLButtonElement;

    const executeQuery = () => {
      const query = input.value.trim();
      if (query) {
        this.onQuery(query);
      }
    };

    submit.addEventListener('click', executeQuery);
    input.addEventListener('keypress', (e) => {
      if (e.key === 'Enter') {
        executeQuery();
      }
    });
  }

  displayResults(results: QueryResult[]): void {
    const resultsContainer = this.container.querySelector('#query-results')!;
    
    if (results.length === 0) {
      resultsContainer.innerHTML = '<div class="result-item">no results</div>';
      return;
    }

    let html = '';
    
    results.forEach((result) => {
      if (result.type === 'symbol') {
        const data = result.data;
        html += `
          <div class="result-item">
            <span class="result-kind">${data.kind}</span>
            <span class="result-name">${data.name}</span>
            <div class="result-location">${data.file_path}:${data.line}</div>
          </div>
        `;
      } else if (result.type === 'count') {
        html += `
          <div class="result-item">
            <span class="result-name">count: ${result.data.count}</span>
          </div>
        `;
      } else {
        html += `
          <div class="result-item">
            <span class="result-name">${JSON.stringify(result.data)}</span>
          </div>
        `;
      }
    });

    resultsContainer.innerHTML = html;
  }

  clearResults(): void {
    const resultsContainer = this.container.querySelector('#query-results')!;
    resultsContainer.innerHTML = '';
  }
}
