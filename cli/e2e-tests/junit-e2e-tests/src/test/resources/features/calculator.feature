Feature: Calculator
  Scenario: Addition of two numbers
    Given I have a calculator
    When I add 5 and 7
    Then the result should be 12

  Scenario: Subtraction of two numbers
    Given I have a calculator
    When I subtract 3 from 10
    Then the result should be 7
