import { isGherkinTest, hasGherkinSteps, parseGherkinSteps } from './gherkinUtils';
import { Test } from '../types/TestReport';

describe('gherkinUtils', () => {
  describe('isGherkinTest', () => {
    it('should return false for null or undefined test', () => {
      expect(isGherkinTest(null)).toBe(false);
      expect(isGherkinTest(undefined)).toBe(false);
    });

    it('should return true for test with .feature file', () => {
      const test: Test = {
        name: 'test1',
        file: 'features/calculator.feature',
        path: ['Calculator'],
        executions: [],
      };
      expect(isGherkinTest(test)).toBe(true);
    });

    it('should return true for test with @tag', () => {
      const test: Test = {
        name: 'test1',
        path: ['Calculator'],
        executions: [],
        tags: ['@smoke'],
      };
      expect(isGherkinTest(test)).toBe(true);
    });

    it('should return true for test with cucumber path', () => {
      const test: Test = {
        name: 'Addition of two numbers',
        path: ['com.testprism.CucumberTest'],
        executions: [],
      };
      expect(isGherkinTest(test)).toBe(true);
    });

    it('should return true for test with Gherkin steps in consoleOutput', () => {
      const test: Test = {
        name: 'test1',
        path: ['RegularSuite'],
        executions: [
          {
            timestamp: '2026-01-01',
            status: 'PASSED',
            durationMs: 10,
            consoleOutput: 'Given I have a calculator\nWhen I add 1 and 2',
          },
        ],
      };
      expect(isGherkinTest(test)).toBe(true);
    });

    it('should return false for regular unit test', () => {
      const test: Test = {
        name: 'testSuccess()',
        path: ['com.testprism.SuccessTest'],
        executions: [],
        tags: ['unit'],
      };
      expect(isGherkinTest(test)).toBe(false);
    });
  });

  describe('hasGherkinSteps', () => {
    it('should return false for empty or undefined output', () => {
      expect(hasGherkinSteps('')).toBe(false);
      expect(hasGherkinSteps(undefined)).toBe(false);
    });

    it('should return true when Given/When/Then is present', () => {
      expect(hasGherkinSteps('Given something\nWhen action\nThen result')).toBe(true);
    });
  });

  describe('parseGherkinSteps', () => {
    it('should parse Gherkin steps and headers and data tables', () => {
      const output = `Feature: Calculator
Rule: Arithmetic
Background:
  Given a calculator
Scenario: Add numbers
  When I add 5 and 7 [PASSED]
  Then the result is 12 [PASSED]
  | a | b |
  | 5 | 7 |`;

      const result = parseGherkinSteps(output);
      expect(result.length).toBe(8);
      expect(result[0].keyword).toBe('Feature');
      expect(result[0].isHeader).toBe(true);
      expect(result[3].keyword).toBe('Given');
      expect(result[5].status).toBe('PASSED');
      expect(result[7].isTable).toBe(true);
      expect(result[7].tableCells).toEqual(['5', '7']);
    });
  });
});
