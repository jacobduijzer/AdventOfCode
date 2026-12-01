import * as util from "../../../util/util";
import * as test from "../../../util/test";
import { normalizeTestCases } from "../../../util/test";
import chalk from "chalk";
import { log, logSolution } from "../../../util/log";
import { performance } from "perf_hooks";

const YEAR = 2026;
const DAY = 1;

// solution path: C:\Users\jacob\Code\github\AdventOfCode\typescript\years\2026\01\index.ts
// data path    : C:\Users\jacob\Code\github\AdventOfCode\typescript\years\2026\01\data.txt
// problem url  : https://adventofcode.com/2026/day/1

function sort(values: string): number[] {
	const counts = new Map<string, number>();

	for (const value of values.trim().split(/\s+/)) {
		counts.set(value, (counts.get(value) ?? 0) + 1);
	}

	return [...counts.entries()].sort((a, b) => b[1] - a[1])
		.map((([value]) => Number(value)));
}

async function p2026day1_part1(input: string, ...params: any[]) {

	return sort(input)
		.slice(0, 3)
		.reduce((total, number) => total * number, 1);
}

async function p2026day1_part2(input: string, ...params: any[]) {

	return sort(input)
		.reverse()
		.slice(0, 3)
		.reduce((total, number) => total * number, 1);
}



async function run() {
	const part1tests: TestCase[] = [{
		input: `57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76`,
		extraArgs: [],
		expected: `186276`
	}
	];
	const part2tests: TestCase[] = [{
		input: `57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76`,
		extraArgs: [],
		expected: `193050`
	}
	];

	const [p1testsNormalized, p2testsNormalized] = normalizeTestCases(part1tests, part2tests);

	// Run tests
	test.beginTests();
	await test.section(async () => {
		for (const testCase of p1testsNormalized) {
			test.logTestResult(testCase, String(await p2026day1_part1(testCase.input, ...(testCase.extraArgs || []))));
		}
	});
	await test.section(async () => {
		for (const testCase of p2testsNormalized) {
			test.logTestResult(testCase, String(await p2026day1_part2(testCase.input, ...(testCase.extraArgs || []))));
		}
	});
	test.endTests();

	// Get input and run program while measuring performance
	const input = await util.getInput(DAY, YEAR);

	const part1Before = performance.now();
	const part1Solution = String(await p2026day1_part1(input));
	const part1After = performance.now();

	const part2Before = performance.now()
	const part2Solution = String(await p2026day1_part2(input));
	const part2After = performance.now();

	logSolution(1, 2024, part1Solution, part2Solution);

	log(chalk.gray("--- Performance ---"));
	log(chalk.gray(`Part 1: ${util.formatTime(part1After - part1Before)}`));
	log(chalk.gray(`Part 2: ${util.formatTime(part2After - part2Before)}`));
	log();
}

run()
	.then(() => {
		process.exit();
	})
	.catch(error => {
		throw error;
	});
