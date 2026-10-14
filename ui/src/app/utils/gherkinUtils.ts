import { Test } from '../types/TestReport';

export interface GherkinStepItem {
  keyword: string;
  text: string;
  isHeader?: boolean;
  isTable?: boolean;
  isDocString?: boolean;
  tableCells?: string[];
  status?: 'PASSED' | 'FAILED' | 'SKIPPED' | 'PENDING';
}

const GHERKIN_KEYWORDS = ['Given', 'When', 'Then', 'And', 'But', '*', 'Background:', 'Scenario:', 'Scenario Outline:', 'Feature:', 'Rule:', 'Examples:'];

export function isGherkinTest(test?: Test | null): boolean {
  if (!test) {
    return false;
  }
  if (test.file?.endsWith('.feature')) {
    return true;
  }
  const pathString = Array.isArray(test.path) ? test.path.join('/') : (test.path ?? '');
  if (pathString.toLowerCase().includes('.feature') || pathString.toLowerCase().includes('cucumber') || pathString.toLowerCase().includes('gherkin')) {
    return true;
  }
  if (test.tags?.some(tag => tag.startsWith('@'))) {
    return true;
  }
  if (test.executions?.some(e => hasGherkinSteps(e.consoleOutput))) {
    return true;
  }
  return false;
}

export function hasGherkinSteps(consoleOutput?: string): boolean {
  if (!consoleOutput) {
    return false;
  }
  return consoleOutput.split('\n').some(line => {
    const trimmed = line.trim();
    return GHERKIN_KEYWORDS.some(kw => trimmed.startsWith(kw));
  });
}

export function parseGherkinSteps(consoleOutput?: string): GherkinStepItem[] {
  if (!consoleOutput) {
    return [];
  }

  const lines = consoleOutput.split('\n');
  const items: GherkinStepItem[] = [];

  for (const line of lines) {
    const trimmed = line.trim();
    if (!trimmed) {
      continue;
    }

    if (trimmed.startsWith('|') && trimmed.endsWith('|')) {
      const cells = trimmed
        .split('|')
        .slice(1, -1)
        .map(cell => cell.trim());
      items.push({
        keyword: '',
        text: trimmed,
        isTable: true,
        tableCells: cells,
      });
      continue;
    }

    if (trimmed.startsWith('"""') || trimmed.startsWith('```')) {
      items.push({
        keyword: '',
        text: trimmed,
        isDocString: true,
      });
      continue;
    }

    let matchedKeyword = '';
    for (const kw of GHERKIN_KEYWORDS) {
      if (trimmed.startsWith(kw)) {
        matchedKeyword = kw;
        break;
      }
    }

    if (matchedKeyword) {
      const remainingText = trimmed.substring(matchedKeyword.length).trim();
      const isHeader = matchedKeyword.endsWith(':');
      let status: 'PASSED' | 'FAILED' | 'SKIPPED' | 'PENDING' | undefined;

      if (remainingText.includes('[PASSED]') || remainingText.includes('passed')) {
        status = 'PASSED';
      } else if (remainingText.includes('[FAILED]') || remainingText.includes('failed')) {
        status = 'FAILED';
      } else if (remainingText.includes('[SKIPPED]') || remainingText.includes('skipped')) {
        status = 'SKIPPED';
      }

      items.push({
        keyword: matchedKeyword.replace(':', ''),
        text: remainingText,
        isHeader,
        status,
      });
    } else {
      items.push({
        keyword: '',
        text: trimmed,
      });
    }
  }

  return items;
}
