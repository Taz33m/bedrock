import * as d3 from 'd3';
import { GraphNode, GraphEdge, GraphData } from '../types';

export class GraphVisualization {
  private svg: any;
  private width: number = 800;
  private height: number = 600;

  constructor(container: string) {
    this.svg = d3.select(container)
      .append('svg')
      .attr('width', this.width)
      .attr('height', this.height);
  }

  render(data: GraphData): void {
    this.svg.selectAll('*').remove();
    
    const graphContainer = this.svg.append('g')
      .attr('class', 'graph-container');

    const node = graphContainer.append('g')
      .selectAll('g')
      .data(data.nodes)
      .enter().append('g')
      .attr('class', 'node')
      .attr('transform', (d: any, i: number) => `translate(${100 + i * 50}, ${100 + (i % 3) * 50})`);

    node.append('circle')
      .attr('r', 8)
      .style('fill', '#4CAF50')
      .style('stroke', '#fff')
      .style('stroke-width', 2);

    node.append('text')
      .text((d: any) => d.name)
      .attr('x', 15)
      .attr('y', 4)
      .style('font-family', 'monospace')
      .style('font-size', '11px')
      .style('fill', '#333');

    console.log(`Rendered ${data.nodes.length} nodes`);
  }

  updateSize(width: number, height: number): void {
    this.width = width;
    this.height = height;
    this.svg.attr('width', width).attr('height', height);
  }

  zoomIn(): void {
    console.log('Zoom in');
  }

  zoomOut(): void {
    console.log('Zoom out');
  }

  resetView(): void {
    console.log('Reset view');
  }
}
