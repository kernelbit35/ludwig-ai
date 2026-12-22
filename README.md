<h1 align="center">Ludwig AI - Declarative ML Model Training on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3178c6?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Ludwig AI - declarative ML configs, tabular and text models, custom model training, Windows ML deployment</i></p>

<p align="center"><img src="./assets/cover.png" alt="Ludwig AI on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://kernelbit35.github.io/ludwig-ai/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A data engineer at a mid-sized logistics company, four years with Ludwig AI, building demand forecasting and text classification models for internal teams, mostly from CSV exports and support tickets.

## Opening question
​
> Q: What does day to day use of Ludwig AI actually look like for you?

Most mornings I edit a YAML config and run `ludwig train` against a fresh CSV. The part I lean on constantly is the preprocessing block: I declare column types once, and Ludwig handles the encoding and splitting for me. No notebook archaeology, no copy-pasted pandas chains.

## On the workflow
​
> Q: How do you start a new project in Ludwig AI?

I copy our team's template config, point `input_features` and `output_features` at the new columns, and run a five-epoch smoke test before going near the full data. The `ludwig preprocess` command shows me the dataset statistics so I catch type mistakes early, while fixing the config is still cheap.
​
> Q: What happens in the middle of a working session?

Usually three or four training runs with small config edits between them. I watch metrics in the `ludwig visualize` reports, and when a run looks good I try a different encoder or a text feature tweak. Keeping configs in git is what makes those comparisons honest. The hyperopt sweep runs while I do something else.

> Q: How do you finish and deliver a model?

I run `ludwig export_torchscript` for the deployment team, or serve the saved model with `ludwig serve` behind our internal API. The saved model directory includes the preprocessing, which is the part nobody thanks you for until the serving drift stops happening. Delivery is one folder, not a pipeline of scripts.

## Hot takes

| Topic | Hot take |
| --- | --- |
| YAML configs | worth learning early |
| Hyperparameter search | run it last, not first |
| Text features | best kept at defaults |
| Feature engineering | overrated once encoders are declared |
| Long training runs | overrated compared to good configs |

## Closing question
​
> Q: What would you tell someone starting with Ludwig AI today?

Put your config files in version control from day one, with the dataset version written in a comment at the top. Every "why did this model change" question I have ever had was answered by a config diff. Also set the random seed explicitly, it saves arguments.

## Notes

Ludwig AI is a product name and trademark of its respective owner. This page is an independent write-up; config syntax, commands, and behavior can change between releases, so check the official documentation for your version.

<!-- m:bf8100c16a -->
