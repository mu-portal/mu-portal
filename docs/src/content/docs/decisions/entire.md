---
title: Entire
description: What Entire does in the workflow of the project, and what stays on GitHub.
sidebar:
  order: 46
---

## Decision

Entire does four jobs in this project. It records the agent sessions, and it shows which sessions run. Its review agents read each pull request that changes one of their paths, and it holds the work item of the running work.

- One trail of Entire tracks the work on one issue while the work runs. The lane makes the trail at the start of the work, and each later branch of the issue joins it. The issues and the GitHub Project keep the backlog and the order.
- The findings of the review agents of Entire are a required step. No finding of Medium or higher is open before the label `review-ready`.
- Two custom review agents carry the rules of the project and its risk rules. Each one reads its text from the checkout, and a push starts it only for a pull request that changes one of its paths.
- The gates of Entire report what is ready. GitHub merges, under the checks `ci-ok` and `merge-gate`. The owner arms the auto-merge or merges by hand.
- For five pull requests that implement a change, the project records what each reviewer found. Then the owner decides which reviews stay.
- The project builds no plugin of Entire.

The rules are on the Contributing page for [Entire](/contributing/entire/).

## Reason

The trail leads while the work runs, because it is the only place that ties a session to its work before a pull request exists. With one trail for each pull request, the implementation and the archive of one issue are two trails. A finding of the first is then not in view during the second.

The issues and the Project stay, because a trail has no milestone, no label and no order. A phase needs all three.

The gates only report, because Entire holds a mirror of a GitHub repository. Entire cannot merge such a repository, and its auto-merge is not available there. Entire posts the result of its gates as a check on the pull request. The rules of `main` do not need that check, so a gate does not stop a merge.

A custom agent reads its text from the checkout, because a rule then has one place. A text in the settings of Entire is a second copy that no pull request changes. A new page of rules does not reach it. Each run of an agent spends credit. So a push starts an agent only for a pull request that changes one of its paths, and the presets have only the paths of the code.

The findings are a required step, because a review that nobody reads has a cost and no effect. The limit is Medium, so that a lane does not stop for each small point.

## Options that lost

- The issue leads and the trail only records. It changes nothing for a lane, but the sessions and the findings of one issue are then in several trails.
- The trails replace the issues and the Project. A trail cannot hold a phase, a kind or an order.
- Entire merges a change after its gates pass. That is not possible for a mirror of a GitHub repository.
- A review agent of Entire runs on a machine of the owner. That is not possible for a mirror either.
- A plugin of Entire sets the status of an issue from the events of a trail. The events of a pull request on GitHub give the same signal, and Entire marks its webhooks as experimental.
- A command of the labs of Entire becomes a required step. Such a command can change or go.

## Source

The OpenSpec change `entire-workflow`.
