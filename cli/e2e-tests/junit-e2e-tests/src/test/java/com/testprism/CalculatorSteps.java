package com.testprism;

import io.cucumber.java.en.Given;
import io.cucumber.java.en.Then;
import io.cucumber.java.en.When;

import static org.junit.jupiter.api.Assertions.assertEquals;

public class CalculatorSteps {
    private int a;
    private int b;
    private int result;

    @Given("I have a calculator")
    public void iHaveACalculator() {
    }

    @When("I add {int} and {int}")
    public void iAddAnd(int num1, int num2) {
        this.a = num1;
        this.b = num2;
        this.result = this.a + this.b;
    }

    @When("I subtract {int} from {int}")
    public void iSubtractFrom(int num1, int num2) {
        this.a = num2;
        this.b = num1;
        this.result = this.a - this.b;
    }

    @Then("the result should be {int}")
    public void theResultShouldBe(int expected) {
        assertEquals(expected, this.result);
    }
}
