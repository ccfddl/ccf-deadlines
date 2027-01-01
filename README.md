# CCF-Deadlines

> Helping researchers track worldwide conference ddls through (agentic) collaboration.

[![LICENSE](https://img.shields.io/github/license/ccfddl/ccf-deadlines)](https://github.com/ccfddl/ccf-deadlines/blob/main/LICENSE)
[![Build Status](https://img.shields.io/github/actions/workflow/status/ccfddl/ccf-deadlines/.github/workflows/deploy.yml?branch=main)](https://github.com/ccfddl/ccf-deadlines/commits/main)
[![Open PRs](https://img.shields.io/github/issues-pr/ccfddl/ccf-deadlines)](https://github.com/ccfddl/ccf-deadlines/pulls)

English | [简体中文](https://translate.google.com/translate?sl=auto&tl=zh&u=https://github.com/ccfddl/ccf-deadlines)

<table>
  <tr>
    <td align="center"><b><a href="https://ccfddl.com/">🌐 Website Portal<br></a>Main Site</b></td>
    <td align="center"><b><a href="https://github.com/ccfddl/ccf-deadlines/tree/main/.readme_assets/applet_qrcode.jpg">📱 Wechat Applet</a><br>Available Now</b></td>
    <td align="center"><b><a href="https://ccfddl.top/">🌐 Tabular Portal</a><br>No Ladder Required</b></td>
  </tr>
  <tr>
    <td align="center"><img src=".readme_assets/screenshot_website.png" width="280px"/></td>
    <td align="center"><img src=".readme_assets/applet_qrcode.jpg" width="240px"/></td>
    <td align="center"><img src=".readme_assets/screenshot_tabular.png" width="280px"/></td>
  </tr>
</table>

### Extensions
<table>
  <tr>
    <td align="center"><b><a href="extensions/cli/readme.md">Python CLI</a><br></b></td>
    <td align="center"><b><a href="https://www.raycast.com/ViGeng/ccfddl?via=ViGeng">Raycast Extension</a><br></b></td>
    <td align="center"><b><a href="https://github.com/superpung/swiftbar-ccfddl/">SwiftBar Plugin</a><br></b></td>
  </tr>
  <tr>
    <td align="center"><a href=".readme_assets/screenshot_pycli.png"><img src=".readme_assets/screenshot_pycli.png" alt="The Python CLI shows the same deadlines in light and dark terminal themes. Open the full-size preview." width="280px"/></a></td>
    <td align="center"><img src=".readme_assets/screenshot_raycast.png" width="280px"/></td>
    <td align="center"><img src="https://raw.githubusercontent.com/superpung/swiftbar-ccfddl/refs/heads/main/docs/preview.png" width="280px"/></td>
  </tr>
    <tr>
    <td align="center"><b><a href="https://github.com/ccfddl/ccf-deadlines/tree/main/extensions/ical">iCal Subscription</a><br></b></td>
    <td align="center"><b><a href="https://github.com/ccfddl/ccf-deadlines/tree/main/extensions/chrome">Chrome Extension</a><br></b></td>
    <td align="center"><b><a href="https://github.com/ccfddl/tui">TUI App</a><br></b></td>
  </tr>
  <tr>
     <td align="center"><img src=".readme_assets/screenshot_iCal.jpg" width="280px"/></td>
     <td align="center"><img src=".readme_assets/screenshot_ccf-ddl-tracker.png" width="280px"/></td>
     <td align="center"><img src=".readme_assets/CCF-Deadlines_TUI_2026-05-01T19_50_27_068657.svg" width="280px"/></td>
  </tr>
  <tr>
    <td align="center"><b><a href="https://github.com/neverbiasu/ccfddl-skills">Agent Skill</a><br></b></td>
    <td align="center"><b><a href="https://github.com/Gerard-Devlin/ccf-ddl-win-bar">Windows Island</a><br></b></td>
    <td align="center"><b><a href="https://github.com/GaAs9000/macos-paper-countdown">macOS Statusbar App</a><br></b></td>
  </tr>
  <tr>
    <td align="center"><img src=".readme_assets/screenshot_agent_skill.png" width="280px"/></td>
    <td align="center"><img src=".readme_assets/screenshot_windows_island.png" width="280px"/></td>
    <td align="center"><img src=".readme_assets/screenshot_macos_paper_countdown.png" width="280px"/></td>
  </tr>
  <tr>
    <td align="center"><b><a href="https://confmap.xiangzi34.com/">Conference Map</a><br></b></td>
  </tr>
  <tr>
    <td align="center"><img src=".readme_assets/screenshot_conference_map.jpg" width="280px"/></td>
  </tr>
</table>

## Terminal queries

The [Python CLI](extensions/cli/readme.md) shows what is due next for each conference, how much time remains and the exact deadline in your local time zone. Add `--details` to see both submission dates and the conference website. From the repository root, run these commands in a Python 3.10+ virtual environment to see up to five editions with deadlines in the next 30 days.

```bash
python -m pip install ./extensions/cli
ccfddl --days 30 --limit 5
```

## MCP

CCFDDL provides a read-only Model Context Protocol (MCP) server for AI clients to search conferences, check published deadlines and opening dates, and retrieve historical acceptance rates. It supports CCF/CORE/THCPL filters, pagination, and timezone conversion.

Connect using **Streamable HTTP** at `https://ccfddl.com/mcp`.

See the [MCP README](worker/mcp/README.md) for details.

## Community Activity
![Alt](https://repobeats.axiom.co/api/embed/98d0169b30fc63bfddcfbf2ac6d73656ef0f9d00.svg "Repobeats analytics image")

## Add/Update a conference

Contributions are welcomed and greatly appreciated!

To add or update information:

- Fork the repo
- Add/Update the yml file of conference/conf_type/conf_name.yml
- Send a [pull request](https://github.com/ccfddl/ccf-deadlines/pulls)

Tips: check [conferences recommended](https://www.ccf.org.cn/Academic_Evaluation/By_category/) or review [pdf](.readme_assets/ccf_recommended_2026.pdf)
## Conference Entry File
Example file: conference/DB/sigmod.yml

```yaml
- title: SIGMOD
  description: ACM Conference on Management of Data
  sub: DB
  rank:
    ccf: A
    core: A*
    thcpl: A
  dblp: sigmod
  confs:
    - year: 2022
      id: sigmod22
      link: http://2022.sigmod.org/
      timeline:
        - deadline: '2021-07-02 17:00:00'
          comment: 'first round'
        - deadline: '2021-09-15 17:00:00'
          comment: 'second round'
      timezone: UTC-8
      date: June 12-17, 2022
      place: Philadelphia, PA, USA
```

Description of the fields:
<table>
   <tr>
      <th colspan="3">Field name</th>
      <th>Description</th>
   </tr>
   <tr>
      <td colspan="3"><code>title</code>*</td>
      <td>Short conference name, without year, uppercase</td>
   </tr>
   <tr>
      <td colspan="3"><code>description</code>*</td>
      <td>Description, or long name, with no session</td>
   </tr>
   <tr>
      <td colspan="3"><code>sub</code>*</td>
      <td>The category that the conference is labeled by CCF. See the matching table below</td>
   </tr>
   <tr>
      <td rowspan="3"><code>rank</code>*</td>
      <td colspan="2"><code>ccf</code>*</td>
      <td>The level that the conference is ranked by CCF, e.g., <code>A</code>, <code>B</code>, <code>C</code>, <code>N</code></td>
   </tr>
   <tr>
   <td colspan="2"><code>core</code></td>
   <td>The level that the conference is ranked by CORE, e.g., <code>A*</code>, <code>A</code>, <code>B</code>, <code>C</code>, <code>N</code></td>
   </tr>
   <tr>
   <td colspan="2"><code>thcpl</code></td>
   <td>The level that the conference is ranked by TH-CPL, e.g., <code>A</code>, <code>B</code>, <code>N</code></td>
   </tr>
   <tr>
      <td colspan="3"><code>dblp</code>*</td>
      <td>The suffix in dblp url, e.g., <code>iccv</code> in https://dblp.org/db/conf/iccv</td>
   </tr>
   <tr>
      <td rowspan="11"><code>confs</code></td>
      <td colspan="2"><code>year</code>*</td>
      <td>Year the conference is happening</td>
   </tr>
   <tr>
      <td colspan="2"><code>id</code>*</td>
      <td>conference name & year, lowercase</td>
   </tr>
   <tr>
      <td colspan="2"><code>link</code>*</td>
      <td>URL to the conference home page</td>
   </tr>
   <tr>
      <td rowspan="5"><code>timeline</code>*</td>
      <td><code>abstract_deadline</code></td>
      <td>Abstract deadline if applicable, optional</td>
   </tr>
   <tr>
      <td><code>deadline</code>*</td>
      <td>Submission Deadline, in the format of <code>yyyy-mm-dd hh:mm:ss</code> or <code>TBD</code></td>
   </tr>
   <tr>
      <td><code>rebuttal_deadline</code></td>
      <td>Rebuttal or author-response deadline for this round, optional</td>
   </tr>
   <tr>
      <td><code>decision_deadline</code></td>
      <td>Final decision deadline for this round, optional</td>
   </tr>
   <tr>
      <td><code>comment</code></td>
      <td>Some comments on the conference, optional</td>
   </tr>
   <tr>
      <td colspan="2"><code>timezone</code>*</td>
      <td>Timezone of deadline, currently support <code>UTC-12</code> ~ <code>UTC+12</code>, <code>AoE</code> & <code>PT</code> (US Pacific Time, auto-adjusts for daylight saving)</td>
   </tr>
   <tr>
      <td colspan="2"><code>date</code>*</td>
      <td>When the main conference is happening, e.g., Mar 12-16, 2021</td>
   </tr>
   <tr>
      <td colspan="2"><code>place</code>*</td>
      <td>Where the main conference is happening, e.g., <code>city, country</code></td>
   </tr>
</table>

Fields marked with asterisk (*) are required.

Deadline defaults are repository conventions: when an official source gives a
calendar date but no clock time, use `23:59:59` on that date. When the source does
not specify a timezone, use `AoE`. Document these defaults in comments where
appropriate; do not present them as times or zones stated by the source. A truly
unpublished date remains `TBD`. Resolve explicit conflicting dates from reliable
official evidence rather than choosing one arbitrarily.

The matching table:

| `sub` | Category name                                                     |
| ----- | ----------------------------------------------------------------- |
| `DS`  | Computer Architecture/Parallel Programming/Storage Technology     |
| `NW`  | Network System                                                    |
| `SC`  | Network and System Security                                       |
| `SE`  | Software Engineering/Operating System/Programming Language Design |
| `DB`  | Database/Data Mining/Information Retrieval                        |
| `CT`  | Computing Theory                                                  |
| `CG`  | Graphics                                                          |
| `AI`  | Artificial Intelligence                                           |
| `HI`  | Computer-Human Interaction                                        |
| `MX`  | Interdiscipline/Mixture/Emerging                                  |

## Contribution

Maintained by [@ccfddl](https://github.com/ccfddl) collaboration.

## License

[![FOSSA Status](https://app.fossa.com/api/projects/git%2Bgithub.com%2Fccfddl%2Fccf-deadlines.svg?type=large)](https://app.fossa.com/projects/git%2Bgithub.com%2Fccfddl%2Fccf-deadlines?ref=badge_large)
