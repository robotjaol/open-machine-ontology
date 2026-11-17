# Product Requirements Document

Version 0.1

## Problem

Engineers spend hours matching machine tags to MES fields by hand. Each machine names tags differently and uses different units. Mistakes reach reports.

## Users

| User | Goal |
| --- | --- |
| Automation engineer | Map tags once, reuse the rule for the next machine |
| MES developer | Read named values with units through one API |
| Plant manager | Trust that a value means what its label says |

## Scope for 0.1

- Define a plant tree with ISA-95 style levels
- Map tag patterns to concepts with unit conversion and range limits
- Receive raw readings and return normalized values
- Show unmapped tags so nothing is lost silently
- Export the tree as Turtle

## Out of scope for 0.1

Live protocol clients, history storage, login, OWL reasoning.

## Success measures

| Measure | Target | How to check |
| --- | --- | --- |
| Share of tags mapped by accepted hint | [x] set after first plant trial | Count rules saved after Suggest |
| Time to map one new machine | [x] baseline needed | Stopwatch before and after |
| Wrong value reaching MES | 0 in test set | Test cases in docs/05-testing.md |
