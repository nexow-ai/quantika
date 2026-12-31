# Quantika — Changelog

All notable changes to Quantika are documented here. This file is generated from the commit history by semantic-release — do not edit it by hand.

Every Conventional Commit type is listed. While Quantika is 0.x, a `feat` or a breaking change cuts a minor and every other type a patch; `1.0.0` is a tag the repo owner pushes by hand. `0.1.0` is the baseline tag the automation started from; its section is the history before it.

## [0.59.0](https://github.com/nexow-ai/quantika/compare/v0.58.0...v0.59.0) (2026-12-31)

### ⚠ BREAKING CHANGES

* **desktop:** quantika --terminal and the OpenGL window it opened are gone. The
terminal app is quantika-cli, in any terminal.

### Features

* build a project's own strategies without a checkout of Quantika ([675daad](https://github.com/nexow-ai/quantika/commit/675daadce40fe2bbe3c47b96e0584b9b8d0d6056))
* **desktop:** draw the glass screen in a window of its own ([b159709](https://github.com/nexow-ai/quantika/commit/b159709f63f8ad0ec917bbed5bd580702f73a71e))
* **desktop:** make installers for Linux, macOS and Windows ([b867256](https://github.com/nexow-ai/quantika/commit/b867256068957d2ba25d06188a6abfbc048ce3b5))
* **glass:** speak to the window over the program's own pipes ([118ebdd](https://github.com/nexow-ai/quantika/commit/118ebdd34b6d91594b4c9a82d0906a7c4b2c0c77))
* hear and speak on macOS and Windows, and show notices there ([290004b](https://github.com/nexow-ai/quantika/commit/290004bc68022f3e8585b465f1aae981ddfaa623))
* run the engine on Windows ([389535e](https://github.com/nexow-ai/quantika/commit/389535e7e20c11bac2733ce1bcffac95e42ca48c))
* **site:** offer Quantika desktop for Windows, macOS and Linux ([7c72ade](https://github.com/nexow-ai/quantika/commit/7c72ade9bd4d4965bce938ff735f040a10372429))

### Bug Fixes

* **data:** read Binance's spot prices where its main address refuses to ([c412e69](https://github.com/nexow-ai/quantika/commit/c412e69c04e9f28d81587b4ad8f59836e114c4ba))
* **data:** write over a torn tick rather than cut it off ([4c9ba5d](https://github.com/nexow-ai/quantika/commit/4c9ba5d383d89fade6ad3c9763a6dafcdceb65e7))
* **glass:** draw dark scroll bars on macOS ([507a121](https://github.com/nexow-ai/quantika/commit/507a12133e77bb8d69c36e326b6e87386ec84138))
* take Windows' reused process numbers and its paths as they are ([9302dfe](https://github.com/nexow-ai/quantika/commit/9302dfea9839b6dcb955aabfc3da40dbcb7ab72a))
* tell Quantika's own programs by name on Windows ([c155ca0](https://github.com/nexow-ai/quantika/commit/c155ca0e3c07c95e5329515ee168330088b2a099))

### Code Refactoring

* keep what each system does its own way in one place ([750b932](https://github.com/nexow-ai/quantika/commit/750b932e55c216cbb41e20effea4c3321f0c9644))

### Documentation

* say that only Linux needs notify-send and parec ([c53f3d1](https://github.com/nexow-ai/quantika/commit/c53f3d1c9011754633e2f5e8739a1fc5ab455106))
* say where to download Quantika desktop ([3c45a1d](https://github.com/nexow-ai/quantika/commit/3c45a1db8c784f95c03cd621bc25e2596bce015f))
* tell Quantika desktop from the terminal app ([399f60a](https://github.com/nexow-ai/quantika/commit/399f60ac14b8b40344152b765531f94ef5e8601a))

### Tests

* run the terminal and socket tests as a Mac allows ([e0e8578](https://github.com/nexow-ai/quantika/commit/e0e8578e57a50d9e60dedceaec4a23aff8a8e43a))
* run the tests as Windows allows ([258f009](https://github.com/nexow-ai/quantika/commit/258f00915a7894e93983700b486871edc9b9dd0e))
* type to cat rather than a shell as the screen changes size ([16e3b9e](https://github.com/nexow-ai/quantika/commit/16e3b9ecb270719502d8f94f37d1f43ae2783e22))

### Continuous Integration

* build and test the window on Linux, macOS and Windows ([0fe31ee](https://github.com/nexow-ai/quantika/commit/0fe31eea1c6d082dd31b1b2a8cd2ae735d9fdc95))
* publish a release once its installers are in it ([41d6492](https://github.com/nexow-ai/quantika/commit/41d6492408b16a66c76303fced1c353047b3bee8))
* test the engine on macOS ([d256326](https://github.com/nexow-ai/quantika/commit/d256326c3bb261655f82713b38806d18b576936c))
* test the engine on Windows ([26e3a67](https://github.com/nexow-ai/quantika/commit/26e3a67a49b01f76021ee3f196d4945f171e0771))

## [0.59.0-dev.6](https://github.com/nexow-ai/quantika/compare/v0.59.0-dev.5...v0.59.0-dev.6) (2026-12-30)

### Features

* **site:** offer Quantika desktop for Windows, macOS and Linux ([7c72ade](https://github.com/nexow-ai/quantika/commit/7c72ade9bd4d4965bce938ff735f040a10372429))

### Documentation

* say where to download Quantika desktop ([3c45a1d](https://github.com/nexow-ai/quantika/commit/3c45a1db8c784f95c03cd621bc25e2596bce015f))

## [0.59.0-dev.5](https://github.com/nexow-ai/quantika/compare/v0.59.0-dev.4...v0.59.0-dev.5) (2026-12-30)

### Features

* **desktop:** make installers for Linux, macOS and Windows ([b867256](https://github.com/nexow-ai/quantika/commit/b867256068957d2ba25d06188a6abfbc048ce3b5))

### Bug Fixes

* **data:** read Binance's spot prices where its main address refuses to ([c412e69](https://github.com/nexow-ai/quantika/commit/c412e69c04e9f28d81587b4ad8f59836e114c4ba))
* **glass:** draw dark scroll bars on macOS ([507a121](https://github.com/nexow-ai/quantika/commit/507a12133e77bb8d69c36e326b6e87386ec84138))

### Continuous Integration

* publish a release once its installers are in it ([41d6492](https://github.com/nexow-ai/quantika/commit/41d6492408b16a66c76303fced1c353047b3bee8))

## [0.59.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.59.0-dev.3...v0.59.0-dev.4) (2026-12-30)

### Features

* build a project's own strategies without a checkout of Quantika ([675daad](https://github.com/nexow-ai/quantika/commit/675daadce40fe2bbe3c47b96e0584b9b8d0d6056))

### Bug Fixes

* tell Quantika's own programs by name on Windows ([c155ca0](https://github.com/nexow-ai/quantika/commit/c155ca0e3c07c95e5329515ee168330088b2a099))

## [0.59.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.59.0-dev.2...v0.59.0-dev.3) (2026-12-30)

### Features

* hear and speak on macOS and Windows, and show notices there ([290004b](https://github.com/nexow-ai/quantika/commit/290004bc68022f3e8585b465f1aae981ddfaa623))

### Documentation

* say that only Linux needs notify-send and parec ([c53f3d1](https://github.com/nexow-ai/quantika/commit/c53f3d1c9011754633e2f5e8739a1fc5ab455106))

## [0.59.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.59.0-dev.1...v0.59.0-dev.2) (2026-12-30)

### ⚠ BREAKING CHANGES

* **desktop:** quantika --terminal and the OpenGL window it opened are gone. The
terminal app is quantika-cli, in any terminal.

### Features

* **desktop:** draw the glass screen in a window of its own ([b159709](https://github.com/nexow-ai/quantika/commit/b159709f63f8ad0ec917bbed5bd580702f73a71e))
* **glass:** speak to the window over the program's own pipes ([118ebdd](https://github.com/nexow-ai/quantika/commit/118ebdd34b6d91594b4c9a82d0906a7c4b2c0c77))

### Documentation

* tell Quantika desktop from the terminal app ([399f60a](https://github.com/nexow-ai/quantika/commit/399f60ac14b8b40344152b765531f94ef5e8601a))

### Continuous Integration

* build and test the window on Linux, macOS and Windows ([0fe31ee](https://github.com/nexow-ai/quantika/commit/0fe31eea1c6d082dd31b1b2a8cd2ae735d9fdc95))

## [0.59.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.58.1-dev.1...v0.59.0-dev.1) (2026-12-30)

### Features

* run the engine on Windows ([389535e](https://github.com/nexow-ai/quantika/commit/389535e7e20c11bac2733ce1bcffac95e42ca48c))

### Bug Fixes

* **data:** write over a torn tick rather than cut it off ([4c9ba5d](https://github.com/nexow-ai/quantika/commit/4c9ba5d383d89fade6ad3c9763a6dafcdceb65e7))
* take Windows' reused process numbers and its paths as they are ([9302dfe](https://github.com/nexow-ai/quantika/commit/9302dfea9839b6dcb955aabfc3da40dbcb7ab72a))

### Tests

* run the tests as Windows allows ([258f009](https://github.com/nexow-ai/quantika/commit/258f00915a7894e93983700b486871edc9b9dd0e))
* type to cat rather than a shell as the screen changes size ([16e3b9e](https://github.com/nexow-ai/quantika/commit/16e3b9ecb270719502d8f94f37d1f43ae2783e22))

### Continuous Integration

* test the engine on Windows ([26e3a67](https://github.com/nexow-ai/quantika/commit/26e3a67a49b01f76021ee3f196d4945f171e0771))

## [0.58.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.58.0...v0.58.1-dev.1) (2026-12-30)

### Code Refactoring

* keep what each system does its own way in one place ([750b932](https://github.com/nexow-ai/quantika/commit/750b932e55c216cbb41e20effea4c3321f0c9644))

### Tests

* run the terminal and socket tests as a Mac allows ([e0e8578](https://github.com/nexow-ai/quantika/commit/e0e8578e57a50d9e60dedceaec4a23aff8a8e43a))

### Continuous Integration

* test the engine on macOS ([d256326](https://github.com/nexow-ai/quantika/commit/d256326c3bb261655f82713b38806d18b576936c))

## [0.58.0](https://github.com/nexow-ai/quantika/compare/v0.57.0...v0.58.0) (2026-12-28)

### Features

* **cli:** give the glass screen the order book, tape, alerts and markets ([c35e9d6](https://github.com/nexow-ai/quantika/commit/c35e9d66097f7bf8ed826bd353874390709d0d7e))
* **desktop:** open the glass screen by default ([fbfac3a](https://github.com/nexow-ai/quantika/commit/fbfac3ab3124cb1b51383483a78a18b69484f0c8))
* **glass:** add options, volatility and order-flow surfaces and the globe ([03db3c4](https://github.com/nexow-ai/quantika/commit/03db3c418741a2ab3954be8031b9093e72808332))
* **glass:** add strategies, backtests, sweeps, replay, runs and live trading ([e9b8912](https://github.com/nexow-ai/quantika/commit/e9b8912f41951b24a2db3543d513a303ca083776))
* **glass:** add the world's markets, news, calendar, economy and countries ([9cd7e83](https://github.com/nexow-ai/quantika/commit/9cd7e83f87bd9303d25c825cec813429b43ae049))
* **glass:** reopen the last project, keep one screen at a time, and quit or leave full screen by a button ([cb0de91](https://github.com/nexow-ai/quantika/commit/cb0de91d28390d909679c21913aad59af3c7c285))
* **glass:** show the run that Kwami makes in the Backtest panel ([15586b4](https://github.com/nexow-ai/quantika/commit/15586b4b7722907e53de746713065bbe1ffd5294))
* **glass:** terminals, agents, mail, WhatsApp and the VPN on the graphical screen ([fc67793](https://github.com/nexow-ai/quantika/commit/fc67793efe59d0202a0c8cb6d087a42d506a90d4))
* **glass:** the web, widgets, projects, broker accounts and the system on the graphical screen ([2298489](https://github.com/nexow-ai/quantika/commit/22984897f6dc7d29b64e1bc8dca0623902ed2a52))
* **keys:** name a key in the project with --use, and ask for what each venue wants ([f9cc35e](https://github.com/nexow-ai/quantika/commit/f9cc35e8c86c6dc75a9ca0825c3ad9dd6a2914c2))
* **site:** show Home, an options desk and a project's screens on the homepage ([3eaa898](https://github.com/nexow-ai/quantika/commit/3eaa898aa37b3d8b727e4ff947f9771d537ac0f7))

### Bug Fixes

* **cli:** let the glass screen's order panel close what's held ([81e286a](https://github.com/nexow-ai/quantika/commit/81e286afbb57ad9e55b05c3e592ca0de86f21514))
* **glass:** draw what's kept, and mend the options table, the runs' chart and Quantika's CPU axis ([987b80d](https://github.com/nexow-ai/quantika/commit/987b80d44ab77efbecbc24ae93aee09d98d84d73))
* **glass:** get the older days first, so that ten years are ten years ([9769f4d](https://github.com/nexow-ai/quantika/commit/9769f4dd6260027f42ebe83437c1eb741feca381))
* **options:** say how the greeks are worked out in plain words ([52aa3ba](https://github.com/nexow-ai/quantika/commit/52aa3ba82428db4c9897cad936e005a0c7d2588f))

### Performance Improvements

* **cli:** draw Kwami's resting face four times a second ([f3aca79](https://github.com/nexow-ai/quantika/commit/f3aca79ed9f62b8f8d5479ffd0e03f96cad97ba4))

### Code Refactoring

* **live:** start a live run in one place for every screen ([782b452](https://github.com/nexow-ai/quantika/commit/782b45247621cd8493a8030a87322d1fde4f730b))
* **panes:** share what the WhatsApp, mail and VPN panes do with other screens ([ce8718d](https://github.com/nexow-ai/quantika/commit/ce8718d20300d4e3a4ecbabfa9187f926fe3524e))

### Documentation

* **app:** describe the glass screen's Markets and World tools ([4058d9f](https://github.com/nexow-ai/quantika/commit/4058d9f15db75513863783c90231ae402e9d0dc9))
* **app:** describe the glass screen's options, order flow and globe ([be9f360](https://github.com/nexow-ai/quantika/commit/be9f36090dac4c9ca546c8b9ba13119fc67c25ce))
* **app:** describe the glass screen's strategy tools ([263ac09](https://github.com/nexow-ai/quantika/commit/263ac09c8693565978d45f826b412e88742ccf7f))
* **app:** describe the graphical screen's agents, mail, chats and VPN ([d0e5cc2](https://github.com/nexow-ai/quantika/commit/d0e5cc2aaa453ecd9601b5ebf03cfcc075763789))
* say that quantika opens the glass screen ([2449895](https://github.com/nexow-ai/quantika/commit/2449895a693bdf41db79f6c80afc2cee82f69193))
* the glass screen's order book, tape, alerts and markets ([4e40a04](https://github.com/nexow-ai/quantika/commit/4e40a046909c9df5f9cf346f0ee559c5c63bc8c6))

## [0.58.0-dev.9](https://github.com/nexow-ai/quantika/compare/v0.58.0-dev.8...v0.58.0-dev.9) (2026-12-28)

### Features

* **desktop:** open the glass screen by default ([fbfac3a](https://github.com/nexow-ai/quantika/commit/fbfac3ab3124cb1b51383483a78a18b69484f0c8))
* **glass:** reopen the last project, keep one screen at a time, and quit or leave full screen by a button ([cb0de91](https://github.com/nexow-ai/quantika/commit/cb0de91d28390d909679c21913aad59af3c7c285))

### Documentation

* say that quantika opens the glass screen ([2449895](https://github.com/nexow-ai/quantika/commit/2449895a693bdf41db79f6c80afc2cee82f69193))

## [0.58.0-dev.8](https://github.com/nexow-ai/quantika/compare/v0.58.0-dev.7...v0.58.0-dev.8) (2026-12-28)

### Features

* **glass:** show the run that Kwami makes in the Backtest panel ([15586b4](https://github.com/nexow-ai/quantika/commit/15586b4b7722907e53de746713065bbe1ffd5294))

### Bug Fixes

* **glass:** draw what's kept, and mend the options table, the runs' chart and Quantika's CPU axis ([987b80d](https://github.com/nexow-ai/quantika/commit/987b80d44ab77efbecbc24ae93aee09d98d84d73))
* **options:** say how the greeks are worked out in plain words ([52aa3ba](https://github.com/nexow-ai/quantika/commit/52aa3ba82428db4c9897cad936e005a0c7d2588f))

## [0.58.0-dev.7](https://github.com/nexow-ai/quantika/compare/v0.58.0-dev.6...v0.58.0-dev.7) (2026-12-28)

### Features

* **glass:** the web, widgets, projects, broker accounts and the system on the graphical screen ([2298489](https://github.com/nexow-ai/quantika/commit/22984897f6dc7d29b64e1bc8dca0623902ed2a52))
* **keys:** name a key in the project with --use, and ask for what each venue wants ([f9cc35e](https://github.com/nexow-ai/quantika/commit/f9cc35e8c86c6dc75a9ca0825c3ad9dd6a2914c2))

### Bug Fixes

* **glass:** get the older days first, so that ten years are ten years ([9769f4d](https://github.com/nexow-ai/quantika/commit/9769f4dd6260027f42ebe83437c1eb741feca381))

## [0.58.0-dev.6](https://github.com/nexow-ai/quantika/compare/v0.58.0-dev.5...v0.58.0-dev.6) (2026-12-28)

### Features

* **glass:** terminals, agents, mail, WhatsApp and the VPN on the graphical screen ([fc67793](https://github.com/nexow-ai/quantika/commit/fc67793efe59d0202a0c8cb6d087a42d506a90d4))

### Code Refactoring

* **panes:** share what the WhatsApp, mail and VPN panes do with other screens ([ce8718d](https://github.com/nexow-ai/quantika/commit/ce8718d20300d4e3a4ecbabfa9187f926fe3524e))

### Documentation

* **app:** describe the graphical screen's agents, mail, chats and VPN ([d0e5cc2](https://github.com/nexow-ai/quantika/commit/d0e5cc2aaa453ecd9601b5ebf03cfcc075763789))

## [0.58.0-dev.5](https://github.com/nexow-ai/quantika/compare/v0.58.0-dev.4...v0.58.0-dev.5) (2026-12-28)

### Features

* **glass:** add strategies, backtests, sweeps, replay, runs and live trading ([e9b8912](https://github.com/nexow-ai/quantika/commit/e9b8912f41951b24a2db3543d513a303ca083776))

### Code Refactoring

* **live:** start a live run in one place for every screen ([782b452](https://github.com/nexow-ai/quantika/commit/782b45247621cd8493a8030a87322d1fde4f730b))

### Documentation

* **app:** describe the glass screen's strategy tools ([263ac09](https://github.com/nexow-ai/quantika/commit/263ac09c8693565978d45f826b412e88742ccf7f))

## [0.58.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.58.0-dev.3...v0.58.0-dev.4) (2026-12-28)

### Features

* **glass:** add options, volatility and order-flow surfaces and the globe ([03db3c4](https://github.com/nexow-ai/quantika/commit/03db3c418741a2ab3954be8031b9093e72808332))

### Documentation

* **app:** describe the glass screen's options, order flow and globe ([be9f360](https://github.com/nexow-ai/quantika/commit/be9f36090dac4c9ca546c8b9ba13119fc67c25ce))

## [0.58.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.58.0-dev.2...v0.58.0-dev.3) (2026-12-28)

### Features

* **glass:** add the world's markets, news, calendar, economy and countries ([9cd7e83](https://github.com/nexow-ai/quantika/commit/9cd7e83f87bd9303d25c825cec813429b43ae049))

### Documentation

* **app:** describe the glass screen's Markets and World tools ([4058d9f](https://github.com/nexow-ai/quantika/commit/4058d9f15db75513863783c90231ae402e9d0dc9))

## [0.58.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.58.0-dev.1...v0.58.0-dev.2) (2026-12-28)

### Features

* **cli:** give the glass screen the order book, tape, alerts and markets ([c35e9d6](https://github.com/nexow-ai/quantika/commit/c35e9d66097f7bf8ed826bd353874390709d0d7e))

### Bug Fixes

* **cli:** let the glass screen's order panel close what's held ([81e286a](https://github.com/nexow-ai/quantika/commit/81e286afbb57ad9e55b05c3e592ca0de86f21514))

### Performance Improvements

* **cli:** draw Kwami's resting face four times a second ([f3aca79](https://github.com/nexow-ai/quantika/commit/f3aca79ed9f62b8f8d5479ffd0e03f96cad97ba4))

### Documentation

* the glass screen's order book, tape, alerts and markets ([4e40a04](https://github.com/nexow-ai/quantika/commit/4e40a046909c9df5f9cf346f0ee559c5c63bc8c6))

## [0.58.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.57.0...v0.58.0-dev.1) (2026-12-28)

### Features

* **site:** show Home, an options desk and a project's screens on the homepage ([3eaa898](https://github.com/nexow-ai/quantika/commit/3eaa898aa37b3d8b727e4ff947f9771d537ac0f7))

## [0.57.0](https://github.com/nexow-ai/quantika/compare/v0.56.0...v0.57.0) (2026-12-28)

### Features

* **cli:** add the glass screen, with Kwami in the middle to trade by voice ([0997bd5](https://github.com/nexow-ai/quantika/commit/0997bd5f815a3b0e54a4a63f81260d3b64c52662))
* **cli:** make the glass screen a trading desk, with its tools in panels ([8a0a075](https://github.com/nexow-ai/quantika/commit/8a0a07552d01e172197714ee95aadbabdbd8abc0))

### Bug Fixes

* **site:** name the markets, not two venues, in the page summary ([b0efece](https://github.com/nexow-ai/quantika/commit/b0efece23e07445a7e8e00fd7c734ed631f68d6d))

### Code Refactoring

* **cli:** work out the prices an order is tried at in one place ([5e73160](https://github.com/nexow-ai/quantika/commit/5e731608355f0c3b0b8a06c0c1b8f98915f264a0))

### Documentation

* **contributing:** say prereleases get no GitHub Release ([06092b1](https://github.com/nexow-ai/quantika/commit/06092b1d7bb9b5720d6a9971db3eb56f0377f499))
* describe the glass screen ([cf558cf](https://github.com/nexow-ai/quantika/commit/cf558cfda7e460cc3b24e50764d91e436282d44c))
* the glass screen's panels, order panel and Kwami's bar ([751b5bb](https://github.com/nexow-ai/quantika/commit/751b5bb37820f75d50fae8321b19b0d0d403a21a))

### Continuous Integration

* **release:** create a GitHub Release for stable versions only ([0166a13](https://github.com/nexow-ai/quantika/commit/0166a1332269999191e5479ca346cf8b37e45a59))

## [0.57.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.56.1-dev.2...v0.57.0-dev.1) (2026-12-28)

### Features

* **cli:** add the glass screen, with Kwami in the middle to trade by voice ([0997bd5](https://github.com/nexow-ai/quantika/commit/0997bd5f815a3b0e54a4a63f81260d3b64c52662))
* **cli:** make the glass screen a trading desk, with its tools in panels ([8a0a075](https://github.com/nexow-ai/quantika/commit/8a0a07552d01e172197714ee95aadbabdbd8abc0))

### Code Refactoring

* **cli:** work out the prices an order is tried at in one place ([5e73160](https://github.com/nexow-ai/quantika/commit/5e731608355f0c3b0b8a06c0c1b8f98915f264a0))

### Documentation

* describe the glass screen ([cf558cf](https://github.com/nexow-ai/quantika/commit/cf558cfda7e460cc3b24e50764d91e436282d44c))
* the glass screen's panels, order panel and Kwami's bar ([751b5bb](https://github.com/nexow-ai/quantika/commit/751b5bb37820f75d50fae8321b19b0d0d403a21a))

## [0.56.1-dev.2](https://github.com/nexow-ai/quantika/compare/v0.56.1-dev.1...v0.56.1-dev.2) (2026-12-28)

### Documentation

* **contributing:** say prereleases get no GitHub Release ([06092b1](https://github.com/nexow-ai/quantika/commit/06092b1d7bb9b5720d6a9971db3eb56f0377f499))

### Continuous Integration

* **release:** create a GitHub Release for stable versions only ([0166a13](https://github.com/nexow-ai/quantika/commit/0166a1332269999191e5479ca346cf8b37e45a59))

## [0.56.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.56.0...v0.56.1-dev.1) (2026-12-28)

### Bug Fixes

* **site:** name the markets, not two venues, in the page summary ([b0efece](https://github.com/nexow-ai/quantika/commit/b0efece23e07445a7e8e00fd7c734ed631f68d6d))

## [0.56.0](https://github.com/nexow-ai/quantika/compare/v0.55.0...v0.56.0) (2026-12-28)

### Features

* **cli:** a chart of Yahoo's forms its last bar from live prices ([48a3398](https://github.com/nexow-ai/quantika/commit/48a33983eaf83f4f074255d8a9ce5114b4b0c3c9))
* **cli:** a new face for the order panel, the account and the chart ([bdcfe6c](https://github.com/nexow-ai/quantika/commit/bdcfe6cd14bffd505b0824e5f38cacd68095aef3))
* **cli:** agents ask for a VPN, and the user confirms it ([3dc2c30](https://github.com/nexow-ai/quantika/commit/3dc2c301a9e9f5c3a746aca9af9e4189944c5dea))
* **cli:** an Email pane that runs email-cli, and quantika-cli email for agents ([960128a](https://github.com/nexow-ai/quantika/commit/960128adb8824f077e741a96220fe481cee1b72c))
* **cli:** keep Claude panes out of vpn-cli's and email-cli's folders ([de26232](https://github.com/nexow-ai/quantika/commit/de26232a07cf48281d12d1d18a427f8d9b6be201))
* **cli:** run vpn-cli in the VPN pane ([eec3661](https://github.com/nexow-ai/quantika/commit/eec3661361ec6645e12474a9e422e2c348cb52c4))
* **cli:** the watchlist, world board and markets list move live ([743ba39](https://github.com/nexow-ai/quantika/commit/743ba39def9ff5c0ea2fab6ba1dfbb79ba514bd6))
* **cli:** wear Quantika Pro, with buttons, tabs and tables in the window's type ([42ee859](https://github.com/nexow-ai/quantika/commit/42ee8595b5699e7cd81e33442c2c93fe9b5e9008))
* **data:** live prices by symbol, from Yahoo's stream and Binance's ([64f9832](https://github.com/nexow-ai/quantika/commit/64f9832c669e7d5404e17d19f60df008c0604582))
* **run:** the accounts take the prices that come live ([e46082a](https://github.com/nexow-ai/quantika/commit/e46082a406388095bb53b79af5c1b11ec896d045))
* **window:** draw the interface's text in Inter, with shapes behind it ([32464f0](https://github.com/nexow-ai/quantika/commit/32464f00e0ee7298e215426e09bf7d06e090eb65))

### Bug Fixes

* **cli:** a lit button's words stand out from its color ([3af76ec](https://github.com/nexow-ai/quantika/commit/3af76ecbd755a788eb2e13d6188d05e50431a377))
* **cli:** draw the flags a program prints whole ([23e8fe1](https://github.com/nexow-ai/quantika/commit/23e8fe1ed6b0ccaeb699a9591317a79d62ff497e))
* **cli:** keep every fact in the large account and chart headers ([3a493b2](https://github.com/nexow-ai/quantika/commit/3a493b2f977327962494eb05203e3111cc705199))
* **cli:** refuse the same hidden characters whatever Rust builds it, and scroll every question ([20dc36c](https://github.com/nexow-ai/quantika/commit/20dc36cd2c9620983b297a9a4c1fd5b50228c4db))

### Documentation

* a Yahoo chart's last bar forms live ([9d7269a](https://github.com/nexow-ai/quantika/commit/9d7269a0a168f5ac4e0458abf3a3ede5460bdd80))
* how agents ask for a VPN ([f594e09](https://github.com/nexow-ai/quantika/commit/f594e095d1caedca28d44152edd178b639923ffc))
* prices that come live ([754a897](https://github.com/nexow-ai/quantika/commit/754a897f02884beaf55537b1cd8fc506bfa8be69))
* the Email pane, and what agents may do with mail ([a296758](https://github.com/nexow-ai/quantika/commit/a296758ee71d3adc0329b372af146010819b6086))
* the VPN pane is vpn-cli ([0d19e8d](https://github.com/nexow-ai/quantika/commit/0d19e8ddbc0ceb68c01fbae0caf0ad2f857fe0f7))
* which prices move live in the app ([3032f76](https://github.com/nexow-ai/quantika/commit/3032f76fc34dabcde0e1295d347a2eca4b0fe108))

### Tests

* **cli:** look for the buttons that open an account ([0f99226](https://github.com/nexow-ai/quantika/commit/0f99226b60590e4c46b74293236653cbf0930651))

### Chores

* merge main into dev ([0a9596a](https://github.com/nexow-ai/quantika/commit/0a9596a0a804a0b3e732a1b99313988b4499acd1))

## [0.56.0-dev.5](https://github.com/nexow-ai/quantika/compare/v0.56.0-dev.4...v0.56.0-dev.5) (2026-12-27)

### Features

* **cli:** a chart of Yahoo's forms its last bar from live prices ([48a3398](https://github.com/nexow-ai/quantika/commit/48a33983eaf83f4f074255d8a9ce5114b4b0c3c9))

### Documentation

* a Yahoo chart's last bar forms live ([9d7269a](https://github.com/nexow-ai/quantika/commit/9d7269a0a168f5ac4e0458abf3a3ede5460bdd80))

## [0.56.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.56.0-dev.3...v0.56.0-dev.4) (2026-12-27)

### Features

* **cli:** a new face for the order panel, the account and the chart ([bdcfe6c](https://github.com/nexow-ai/quantika/commit/bdcfe6cd14bffd505b0824e5f38cacd68095aef3))
* **cli:** an Email pane that runs email-cli, and quantika-cli email for agents ([960128a](https://github.com/nexow-ai/quantika/commit/960128adb8824f077e741a96220fe481cee1b72c))
* **cli:** the watchlist, world board and markets list move live ([743ba39](https://github.com/nexow-ai/quantika/commit/743ba39def9ff5c0ea2fab6ba1dfbb79ba514bd6))
* **cli:** wear Quantika Pro, with buttons, tabs and tables in the window's type ([42ee859](https://github.com/nexow-ai/quantika/commit/42ee8595b5699e7cd81e33442c2c93fe9b5e9008))
* **window:** draw the interface's text in Inter, with shapes behind it ([32464f0](https://github.com/nexow-ai/quantika/commit/32464f00e0ee7298e215426e09bf7d06e090eb65))

### Bug Fixes

* **cli:** a lit button's words stand out from its color ([3af76ec](https://github.com/nexow-ai/quantika/commit/3af76ecbd755a788eb2e13d6188d05e50431a377))
* **cli:** keep every fact in the large account and chart headers ([3a493b2](https://github.com/nexow-ai/quantika/commit/3a493b2f977327962494eb05203e3111cc705199))
* **cli:** refuse the same hidden characters whatever Rust builds it, and scroll every question ([20dc36c](https://github.com/nexow-ai/quantika/commit/20dc36cd2c9620983b297a9a4c1fd5b50228c4db))

### Documentation

* the Email pane, and what agents may do with mail ([a296758](https://github.com/nexow-ai/quantika/commit/a296758ee71d3adc0329b372af146010819b6086))
* which prices move live in the app ([3032f76](https://github.com/nexow-ai/quantika/commit/3032f76fc34dabcde0e1295d347a2eca4b0fe108))

### Tests

* **cli:** look for the buttons that open an account ([0f99226](https://github.com/nexow-ai/quantika/commit/0f99226b60590e4c46b74293236653cbf0930651))

## [0.56.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.56.0-dev.2...v0.56.0-dev.3) (2026-12-27)

### Features

* **data:** live prices by symbol, from Yahoo's stream and Binance's ([64f9832](https://github.com/nexow-ai/quantika/commit/64f9832c669e7d5404e17d19f60df008c0604582))
* **run:** the accounts take the prices that come live ([e46082a](https://github.com/nexow-ai/quantika/commit/e46082a406388095bb53b79af5c1b11ec896d045))

### Documentation

* prices that come live ([754a897](https://github.com/nexow-ai/quantika/commit/754a897f02884beaf55537b1cd8fc506bfa8be69))

## [0.56.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.56.0-dev.1...v0.56.0-dev.2) (2026-12-27)

### Features

* **cli:** agents ask for a VPN, and the user confirms it ([3dc2c30](https://github.com/nexow-ai/quantika/commit/3dc2c301a9e9f5c3a746aca9af9e4189944c5dea))
* **cli:** keep Claude panes out of vpn-cli's and email-cli's folders ([de26232](https://github.com/nexow-ai/quantika/commit/de26232a07cf48281d12d1d18a427f8d9b6be201))

### Documentation

* how agents ask for a VPN ([f594e09](https://github.com/nexow-ai/quantika/commit/f594e095d1caedca28d44152edd178b639923ffc))

## [0.56.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.55.0...v0.56.0-dev.1) (2026-12-27)

### Features

* **cli:** run vpn-cli in the VPN pane ([eec3661](https://github.com/nexow-ai/quantika/commit/eec3661361ec6645e12474a9e422e2c348cb52c4))

### Bug Fixes

* **cli:** draw the flags a program prints whole ([23e8fe1](https://github.com/nexow-ai/quantika/commit/23e8fe1ed6b0ccaeb699a9591317a79d62ff497e))

### Documentation

* the VPN pane is vpn-cli ([0d19e8d](https://github.com/nexow-ai/quantika/commit/0d19e8ddbc0ceb68c01fbae0caf0ad2f857fe0f7))

### Chores

* merge main into dev ([0a9596a](https://github.com/nexow-ai/quantika/commit/0a9596a0a804a0b3e732a1b99313988b4499acd1))

## [0.55.0](https://github.com/nexow-ai/quantika/compare/v0.54.0...v0.55.0) (2026-12-27)

### Features

* **cli:** flash a price that changes ([7172e93](https://github.com/nexow-ai/quantika/commit/7172e938b5e1bc994c5c6bdf1966229116f0b6b3))
* **cli:** give each pane a flat header for a border ([db47f18](https://github.com/nexow-ai/quantika/commit/db47f184b6d589cb5953559d54d94ce7d85e5d67))
* **cli:** Home, the first screen of every project ([0d0dfd9](https://github.com/nexow-ai/quantika/commit/0d0dfd94412fb301036632294fbf929e0f398fc5))
* **cli:** keep green and red for prices ([d76f08a](https://github.com/nexow-ai/quantika/commit/d76f08a7714cec041209c9caff7a6f4eafa0b174))
* **cli:** show what's selected on a softer ground ([040e64d](https://github.com/nexow-ai/quantika/commit/040e64d2b3f2ce64702438e18ada80f6a650f609))
* **cli:** the movers tool takes US stocks ([de3f5a3](https://github.com/nexow-ai/quantika/commit/de3f5a3bc776251be3e219362e744935c5f88483))
* **cli:** world board, every kind of market at once ([8aeaac8](https://github.com/nexow-ai/quantika/commit/8aeaac8557e269b2ada789fa494e151ebd2b2606))
* **data:** each quote's trading session, and when a market opens ([4f6a70f](https://github.com/nexow-ai/quantika/commit/4f6a70f2f206745e335f71ce6e237f787340c4b7))
* **desktop:** draw a flat panel behind each pane ([c8a694c](https://github.com/nexow-ai/quantika/commit/c8a694cf9674df37744a22d931eda54c50782c20))

### Bug Fixes

* **cli:** wear the theme another project put on ([fdba7c7](https://github.com/nexow-ai/quantika/commit/fdba7c75184b0555cf73f77d453d94c512318df0))

### Documentation

* add the Contributor Covenant code of conduct ([d813f73](https://github.com/nexow-ai/quantika/commit/d813f734abf6bdd9172175a386ccffe7a0d146e4))
* describe the flat look, and what green and red are for ([a4973ba](https://github.com/nexow-ai/quantika/commit/a4973bacdb7a9650a9f0bf23be2527c122f09dda))
* Home and the world board ([5a5c6fd](https://github.com/nexow-ai/quantika/commit/5a5c6fd808291967c6aff6b54528d3adfdd52e9e))

### Chores

* **github:** add bug and feature issue forms ([a2d4602](https://github.com/nexow-ai/quantika/commit/a2d46023027e454b2fb9133ac9d419e6afe2bd21))

## [0.55.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.55.0-dev.1...v0.55.0-dev.2) (2026-12-27)

### Features

* **cli:** Home, the first screen of every project ([0d0dfd9](https://github.com/nexow-ai/quantika/commit/0d0dfd94412fb301036632294fbf929e0f398fc5))
* **cli:** the movers tool takes US stocks ([de3f5a3](https://github.com/nexow-ai/quantika/commit/de3f5a3bc776251be3e219362e744935c5f88483))
* **cli:** world board, every kind of market at once ([8aeaac8](https://github.com/nexow-ai/quantika/commit/8aeaac8557e269b2ada789fa494e151ebd2b2606))
* **data:** each quote's trading session, and when a market opens ([4f6a70f](https://github.com/nexow-ai/quantika/commit/4f6a70f2f206745e335f71ce6e237f787340c4b7))

### Documentation

* Home and the world board ([5a5c6fd](https://github.com/nexow-ai/quantika/commit/5a5c6fd808291967c6aff6b54528d3adfdd52e9e))

## [0.55.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.54.1-dev.1...v0.55.0-dev.1) (2026-12-27)

### Features

* **cli:** flash a price that changes ([7172e93](https://github.com/nexow-ai/quantika/commit/7172e938b5e1bc994c5c6bdf1966229116f0b6b3))
* **cli:** give each pane a flat header for a border ([db47f18](https://github.com/nexow-ai/quantika/commit/db47f184b6d589cb5953559d54d94ce7d85e5d67))
* **cli:** keep green and red for prices ([d76f08a](https://github.com/nexow-ai/quantika/commit/d76f08a7714cec041209c9caff7a6f4eafa0b174))
* **cli:** show what's selected on a softer ground ([040e64d](https://github.com/nexow-ai/quantika/commit/040e64d2b3f2ce64702438e18ada80f6a650f609))
* **desktop:** draw a flat panel behind each pane ([c8a694c](https://github.com/nexow-ai/quantika/commit/c8a694cf9674df37744a22d931eda54c50782c20))

### Bug Fixes

* **cli:** wear the theme another project put on ([fdba7c7](https://github.com/nexow-ai/quantika/commit/fdba7c75184b0555cf73f77d453d94c512318df0))

### Documentation

* describe the flat look, and what green and red are for ([a4973ba](https://github.com/nexow-ai/quantika/commit/a4973bacdb7a9650a9f0bf23be2527c122f09dda))

## [0.54.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.54.0...v0.54.1-dev.1) (2026-12-27)

### Documentation

* add the Contributor Covenant code of conduct ([d813f73](https://github.com/nexow-ai/quantika/commit/d813f734abf6bdd9172175a386ccffe7a0d146e4))

### Chores

* **github:** add bug and feature issue forms ([a2d4602](https://github.com/nexow-ai/quantika/commit/a2d46023027e454b2fb9133ac9d419e6afe2bd21))

## [0.54.0](https://github.com/nexow-ai/quantika/compare/v0.53.0...v0.54.0) (2026-12-27)

### Features

* **cli:** drag what a pane can show out of the panel onto the panes ([2d1b32d](https://github.com/nexow-ai/quantika/commit/2d1b32d971af6ad3bd1f0292e19d59bfdaf69ff7))
* **cli:** put all a pane can show, and the menus, on a bar on the right ([e56599a](https://github.com/nexow-ai/quantika/commit/e56599a7ddec1c5e39dac486d6c75d6ff0aab002))

### Documentation

* describe the bar on the right and what the footer has now ([afd539e](https://github.com/nexow-ai/quantika/commit/afd539eb3c65633c3b055bca6b21824c71a60621))

## [0.54.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.53.0...v0.54.0-dev.1) (2026-12-27)

### Features

* **cli:** drag what a pane can show out of the panel onto the panes ([2d1b32d](https://github.com/nexow-ai/quantika/commit/2d1b32d971af6ad3bd1f0292e19d59bfdaf69ff7))
* **cli:** put all a pane can show, and the menus, on a bar on the right ([e56599a](https://github.com/nexow-ai/quantika/commit/e56599a7ddec1c5e39dac486d6c75d6ff0aab002))

### Documentation

* describe the bar on the right and what the footer has now ([afd539e](https://github.com/nexow-ai/quantika/commit/afd539eb3c65633c3b055bca6b21824c71a60621))

## [0.53.0](https://github.com/nexow-ai/quantika/compare/v0.52.1...v0.53.0) (2026-12-27)

### Features

* **app:** a project's screens are the tabs on its top row ([32f50fe](https://github.com/nexow-ai/quantika/commit/32f50feb4a81e11da2e25bbd88aac88cec308fcc))
* **app:** keep what came of the last order in the footer ([99812cd](https://github.com/nexow-ai/quantika/commit/99812cd5ac4a67929cd0a32bd32915b3f4e8470e))
* **app:** the projects are on a bar on the left ([540327a](https://github.com/nexow-ai/quantika/commit/540327ad16567436c7b7447931e288d032b47530))
* **trading:** say when an order on a shut market should fill ([eb30638](https://github.com/nexow-ai/quantika/commit/eb30638060a903af5c77262232c3e21bb2cc5503))
* **window:** go to a project's tab, or open it ([0b4b70d](https://github.com/nexow-ai/quantika/commit/0b4b70d14922b1b87f97b3f47cf042925a2eff22))
* **window:** the tabs' keys go between a project's screens ([36af8ac](https://github.com/nexow-ai/quantika/commit/36af8ac4a5b515b2b951f476f1074270d14521f0))

### Bug Fixes

* **data:** futures don't trade on weekends nor in their daily break ([bd23389](https://github.com/nexow-ai/quantika/commit/bd23389c612cca10359dfae98ad65a8d82e67f34))
* **data:** the watchlist's futures and currencies aren't open on weekends ([d25b1ef](https://github.com/nexow-ai/quantika/commit/d25b1ef2ba21d7e695f6149f0ee869423cf5f2ce))
* **trading:** read a pair of currencies however it's written ([f029163](https://github.com/nexow-ai/quantika/commit/f0291639ab61aa19977d70b648441bc3abe356f4))

### Code Refactoring

* **app:** one way to cut a text to a width ([d8fdb2b](https://github.com/nexow-ai/quantika/commit/d8fdb2b1c41635006f06e2fe91731e19c85ca133))
* **core:** keep the weekday and how long a time is with the other time helpers ([2b47a1d](https://github.com/nexow-ai/quantika/commit/2b47a1d302a6f997faaac233cd36cb932309b5c1))

### Documentation

* a project's screens and their keys ([dbadcfd](https://github.com/nexow-ai/quantika/commit/dbadcfd596f38775c8ac517e38507c464f73f472))
* the projects' bar, and what goes on in the ones behind ([b945635](https://github.com/nexow-ai/quantika/commit/b945635e0d1477322851d6b674047e678b4a2446))

## [0.53.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.53.0-dev.2...v0.53.0-dev.3) (2026-12-27)

### Features

* **app:** the projects are on a bar on the left ([540327a](https://github.com/nexow-ai/quantika/commit/540327ad16567436c7b7447931e288d032b47530))
* **window:** go to a project's tab, or open it ([0b4b70d](https://github.com/nexow-ai/quantika/commit/0b4b70d14922b1b87f97b3f47cf042925a2eff22))

### Code Refactoring

* **app:** one way to cut a text to a width ([d8fdb2b](https://github.com/nexow-ai/quantika/commit/d8fdb2b1c41635006f06e2fe91731e19c85ca133))

### Documentation

* the projects' bar, and what goes on in the ones behind ([b945635](https://github.com/nexow-ai/quantika/commit/b945635e0d1477322851d6b674047e678b4a2446))

## [0.53.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.53.0-dev.1...v0.53.0-dev.2) (2026-12-27)

### Features

* **app:** a project's screens are the tabs on its top row ([32f50fe](https://github.com/nexow-ai/quantika/commit/32f50feb4a81e11da2e25bbd88aac88cec308fcc))
* **window:** the tabs' keys go between a project's screens ([36af8ac](https://github.com/nexow-ai/quantika/commit/36af8ac4a5b515b2b951f476f1074270d14521f0))

### Bug Fixes

* **data:** the watchlist's futures and currencies aren't open on weekends ([d25b1ef](https://github.com/nexow-ai/quantika/commit/d25b1ef2ba21d7e695f6149f0ee869423cf5f2ce))

### Documentation

* a project's screens and their keys ([dbadcfd](https://github.com/nexow-ai/quantika/commit/dbadcfd596f38775c8ac517e38507c464f73f472))

## [0.53.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.52.1...v0.53.0-dev.1) (2026-12-27)

### Features

* **app:** keep what came of the last order in the footer ([99812cd](https://github.com/nexow-ai/quantika/commit/99812cd5ac4a67929cd0a32bd32915b3f4e8470e))
* **trading:** say when an order on a shut market should fill ([eb30638](https://github.com/nexow-ai/quantika/commit/eb30638060a903af5c77262232c3e21bb2cc5503))

### Bug Fixes

* **data:** futures don't trade on weekends nor in their daily break ([bd23389](https://github.com/nexow-ai/quantika/commit/bd23389c612cca10359dfae98ad65a8d82e67f34))
* **trading:** read a pair of currencies however it's written ([f029163](https://github.com/nexow-ai/quantika/commit/f0291639ab61aa19977d70b648441bc3abe356f4))

### Code Refactoring

* **core:** keep the weekday and how long a time is with the other time helpers ([2b47a1d](https://github.com/nexow-ai/quantika/commit/2b47a1d302a6f997faaac233cd36cb932309b5c1))

## [0.52.1](https://github.com/nexow-ai/quantika/compare/v0.52.0...v0.52.1) (2026-12-27)

### Bug Fixes

* **cli:** sign a VPN in before turning it on, and open its browser sign-in ([bccd40a](https://github.com/nexow-ai/quantika/commit/bccd40a41d1ec9788e02ebd6bd42fc89ed25358c))

### Documentation

* signing a VPN in as it's turned on ([57a3d5d](https://github.com/nexow-ai/quantika/commit/57a3d5df5f19e875d6edbd6d3a58032e91a6a84e))

## [0.52.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.52.0...v0.52.1-dev.1) (2026-12-27)

### Bug Fixes

* **cli:** sign a VPN in before turning it on, and open its browser sign-in ([bccd40a](https://github.com/nexow-ai/quantika/commit/bccd40a41d1ec9788e02ebd6bd42fc89ed25358c))

### Documentation

* signing a VPN in as it's turned on ([57a3d5d](https://github.com/nexow-ai/quantika/commit/57a3d5df5f19e875d6edbd6d3a58032e91a6a84e))

## [0.52.0](https://github.com/nexow-ai/quantika/compare/v0.51.0...v0.52.0) (2026-12-27)

### Features

* **cli:** a grid of charts of a watchlist, basket or library group ([77e23ec](https://github.com/nexow-ai/quantika/commit/77e23ec37c613eb087054c79f9e9d25a90c53ba0))
* **cli:** a right-click menu inside every pane ([7610a51](https://github.com/nexow-ai/quantika/commit/7610a5126fc7371b570535d1ee2a3d452d4ebfb8))
* **cli:** chart styles and a log scale, on one axis ([1a2b9bc](https://github.com/nexow-ai/quantika/commit/1a2b9bc1a102490a03f62fa1a2fc2bb02cadf719))
* **cli:** drag a chart back in time, zoom at the pointer, and fetch older bars ([a6c22a7](https://github.com/nexow-ai/quantika/commit/a6c22a7b074207e5869e5e2bc6752b0b0deec54d))
* **cli:** drawings and levels on charts ([08f5853](https://github.com/nexow-ai/quantika/commit/08f585397f37f9211707665fced788992d1b7567))
* **cli:** find any market by name wherever one is asked ([335f40f](https://github.com/nexow-ai/quantika/commit/335f40fcb1e1c189fc499b44095d921c4d82b287))
* **cli:** indicators on charts ([e00d187](https://github.com/nexow-ai/quantika/commit/e00d18700ef3e3d9e631326fab88d0a208c14150))
* **cli:** keep a basket's name as its file is spelled ([5244c51](https://github.com/nexow-ai/quantika/commit/5244c51ad8bc470168f34ac79a2203e3e2bf8f1b))
* **cli:** send a basket's order from the order ticket ([bfb366c](https://github.com/nexow-ai/quantika/commit/bfb366cef2f8ae842c85bc4a83a07c52843928ef))
* **cli:** several symbols on one chart ([53e2ee0](https://github.com/nexow-ai/quantika/commit/53e2ee00b95e445011e2dd02aa931bc15af00747))
* **cli:** the Basket pane ([446ac83](https://github.com/nexow-ai/quantika/commit/446ac832064d2b0fb9f1fc8b80f2d61072adfdb7))
* **cli:** the forming bar and live bid and ask on charts ([a8dc930](https://github.com/nexow-ai/quantika/commit/a8dc930e78b7d315506944c609b675670aac4dd6))
* **data:** rank the library's markets for a name or a symbol ([9db5871](https://github.com/nexow-ai/quantika/commit/9db587126f977b8517d0132bd73a665c384439c4))
* **engine:** Bollinger, MACD, VWAP, Donchian, Stochastic, ADX and Supertrend, and volume profile ([e4531d2](https://github.com/nexow-ai/quantika/commit/e4531d23f87e934c4a70978f68c25dfc9f9b1c2d))
* **run:** baskets, weighted indexes used like any symbol ([b42c17a](https://github.com/nexow-ai/quantika/commit/b42c17a462aacfca82baade6c2f43d4e8dbb1afb))
* **run:** trade a basket on paper as its members, across venues and currencies ([df0585a](https://github.com/nexow-ai/quantika/commit/df0585a8f46207714ac329d55051f33068b6445a))
* **run:** what each of a basket's members did ([15fa982](https://github.com/nexow-ai/quantika/commit/15fa9821c760749e472efa5fcca1d360938b0b86))

### Bug Fixes

* **cli:** correlate markets by the American day they overlap, not the date ([80cdf60](https://github.com/nexow-ai/quantika/commit/80cdf60be913f39f375f92e25f2991e14ea1c6b9))
* **cli:** keep the library's spelling of a typed symbol ([f75266e](https://github.com/nexow-ai/quantika/commit/f75266ef977b6532daaab38716423c31cd2b272b))
* **desktop:** reopen every kept tab in one window ([6971e98](https://github.com/nexow-ai/quantika/commit/6971e98e248350925787233dc6dd5799af2b30cf))

### Code Refactoring

* **cli:** keep as many pictures as a pane draws ([24db405](https://github.com/nexow-ai/quantika/commit/24db4058f96ac5331a977b126a6ffed12c77cfe3))
* **engine:** Pearson's correlation in stats, for Correlation and baskets ([b0cce83](https://github.com/nexow-ai/quantika/commit/b0cce83a69e95ede3c4953c0116f63b816f578d3))

### Documentation

* baskets ([9ed2734](https://github.com/nexow-ai/quantika/commit/9ed2734455d1ebe11f6a425ffd68777f6445a721))
* chart styles, the log scale, dragging and older bars ([cf7c6a8](https://github.com/nexow-ai/quantika/commit/cf7c6a8bf8553a9e42381891a19e22486f9ff9e0))
* **data:** say how best ranks without linking a private item ([726b100](https://github.com/nexow-ai/quantika/commit/726b10053b4cf053cb803e0f5d3006b4223cd61d))
* drawings and levels on charts ([c7003ed](https://github.com/nexow-ai/quantika/commit/c7003ed658b5217cefb278b7ad9cc40a8bae18ae))
* finding markets by name, and the menu inside a pane ([7aad064](https://github.com/nexow-ai/quantika/commit/7aad064d9ff720f3bea1be534177f8d70b705f45))
* indicators on charts ([0738415](https://github.com/nexow-ai/quantika/commit/07384153285f600867578790e81c4378ddf7a2fa))
* live bars and the bid and ask on charts ([34db43e](https://github.com/nexow-ai/quantika/commit/34db43e5114f8f45abee79b53505756663804047))
* several markets on one chart, and the day they line up by ([e02e393](https://github.com/nexow-ai/quantika/commit/e02e3934d576c174e7940a6f66b0cdc464acee78))
* the Basket pane ([a8d8100](https://github.com/nexow-ai/quantika/commit/a8d81005a38337eec32ea2ab81efb54028bbf314))
* the Charts pane ([03b9513](https://github.com/nexow-ai/quantika/commit/03b9513741259ea27896d3052c7032c032c62b5f))
* trading and backtesting a basket ([7977be8](https://github.com/nexow-ai/quantika/commit/7977be8a4808807f017afa5a6f97e78ab0355d5a))

### Tests

* **cli:** open the sample account at noon ([7bc95e2](https://github.com/nexow-ai/quantika/commit/7bc95e25c6b9f5ef04e3458d511907085568eeeb))

## [0.52.0-dev.11](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.10...v0.52.0-dev.11) (2026-12-27)

### Features

* **cli:** send a basket's order from the order ticket ([bfb366c](https://github.com/nexow-ai/quantika/commit/bfb366cef2f8ae842c85bc4a83a07c52843928ef))
* **run:** trade a basket on paper as its members, across venues and currencies ([df0585a](https://github.com/nexow-ai/quantika/commit/df0585a8f46207714ac329d55051f33068b6445a))

### Documentation

* trading and backtesting a basket ([7977be8](https://github.com/nexow-ai/quantika/commit/7977be8a4808807f017afa5a6f97e78ab0355d5a))

## [0.52.0-dev.10](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.9...v0.52.0-dev.10) (2026-12-27)

### Features

* **cli:** a grid of charts of a watchlist, basket or library group ([77e23ec](https://github.com/nexow-ai/quantika/commit/77e23ec37c613eb087054c79f9e9d25a90c53ba0))

### Code Refactoring

* **cli:** keep as many pictures as a pane draws ([24db405](https://github.com/nexow-ai/quantika/commit/24db4058f96ac5331a977b126a6ffed12c77cfe3))

### Documentation

* the Charts pane ([03b9513](https://github.com/nexow-ai/quantika/commit/03b9513741259ea27896d3052c7032c032c62b5f))

## [0.52.0-dev.9](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.8...v0.52.0-dev.9) (2026-12-27)

### Features

* **cli:** the Basket pane ([446ac83](https://github.com/nexow-ai/quantika/commit/446ac832064d2b0fb9f1fc8b80f2d61072adfdb7))
* **run:** what each of a basket's members did ([15fa982](https://github.com/nexow-ai/quantika/commit/15fa9821c760749e472efa5fcca1d360938b0b86))

### Code Refactoring

* **engine:** Pearson's correlation in stats, for Correlation and baskets ([b0cce83](https://github.com/nexow-ai/quantika/commit/b0cce83a69e95ede3c4953c0116f63b816f578d3))

### Documentation

* the Basket pane ([a8d8100](https://github.com/nexow-ai/quantika/commit/a8d81005a38337eec32ea2ab81efb54028bbf314))

## [0.52.0-dev.8](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.7...v0.52.0-dev.8) (2026-12-27)

### Features

* **cli:** drawings and levels on charts ([08f5853](https://github.com/nexow-ai/quantika/commit/08f585397f37f9211707665fced788992d1b7567))

### Documentation

* drawings and levels on charts ([c7003ed](https://github.com/nexow-ai/quantika/commit/c7003ed658b5217cefb278b7ad9cc40a8bae18ae))

## [0.52.0-dev.7](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.6...v0.52.0-dev.7) (2026-12-27)

### Features

* **cli:** keep a basket's name as its file is spelled ([5244c51](https://github.com/nexow-ai/quantika/commit/5244c51ad8bc470168f34ac79a2203e3e2bf8f1b))
* **run:** baskets, weighted indexes used like any symbol ([b42c17a](https://github.com/nexow-ai/quantika/commit/b42c17a462aacfca82baade6c2f43d4e8dbb1afb))

### Documentation

* baskets ([9ed2734](https://github.com/nexow-ai/quantika/commit/9ed2734455d1ebe11f6a425ffd68777f6445a721))

## [0.52.0-dev.6](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.5...v0.52.0-dev.6) (2026-12-27)

### Bug Fixes

* **desktop:** reopen every kept tab in one window ([6971e98](https://github.com/nexow-ai/quantika/commit/6971e98e248350925787233dc6dd5799af2b30cf))

## [0.52.0-dev.5](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.4...v0.52.0-dev.5) (2026-12-27)

### Features

* **cli:** several symbols on one chart ([53e2ee0](https://github.com/nexow-ai/quantika/commit/53e2ee00b95e445011e2dd02aa931bc15af00747))

### Bug Fixes

* **cli:** correlate markets by the American day they overlap, not the date ([80cdf60](https://github.com/nexow-ai/quantika/commit/80cdf60be913f39f375f92e25f2991e14ea1c6b9))

### Documentation

* several markets on one chart, and the day they line up by ([e02e393](https://github.com/nexow-ai/quantika/commit/e02e3934d576c174e7940a6f66b0cdc464acee78))

## [0.52.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.3...v0.52.0-dev.4) (2026-12-27)

### Features

* **cli:** indicators on charts ([e00d187](https://github.com/nexow-ai/quantika/commit/e00d18700ef3e3d9e631326fab88d0a208c14150))
* **engine:** Bollinger, MACD, VWAP, Donchian, Stochastic, ADX and Supertrend, and volume profile ([e4531d2](https://github.com/nexow-ai/quantika/commit/e4531d23f87e934c4a70978f68c25dfc9f9b1c2d))

### Documentation

* indicators on charts ([0738415](https://github.com/nexow-ai/quantika/commit/07384153285f600867578790e81c4378ddf7a2fa))

## [0.52.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.2...v0.52.0-dev.3) (2026-12-27)

### Features

* **cli:** the forming bar and live bid and ask on charts ([a8dc930](https://github.com/nexow-ai/quantika/commit/a8dc930e78b7d315506944c609b675670aac4dd6))

### Documentation

* live bars and the bid and ask on charts ([34db43e](https://github.com/nexow-ai/quantika/commit/34db43e5114f8f45abee79b53505756663804047))

## [0.52.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.52.0-dev.1...v0.52.0-dev.2) (2026-12-27)

### Features

* **cli:** chart styles and a log scale, on one axis ([1a2b9bc](https://github.com/nexow-ai/quantika/commit/1a2b9bc1a102490a03f62fa1a2fc2bb02cadf719))
* **cli:** drag a chart back in time, zoom at the pointer, and fetch older bars ([a6c22a7](https://github.com/nexow-ai/quantika/commit/a6c22a7b074207e5869e5e2bc6752b0b0deec54d))

### Documentation

* chart styles, the log scale, dragging and older bars ([cf7c6a8](https://github.com/nexow-ai/quantika/commit/cf7c6a8bf8553a9e42381891a19e22486f9ff9e0))

## [0.52.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.51.0...v0.52.0-dev.1) (2026-12-26)

### Features

* **cli:** a right-click menu inside every pane ([7610a51](https://github.com/nexow-ai/quantika/commit/7610a5126fc7371b570535d1ee2a3d452d4ebfb8))
* **cli:** find any market by name wherever one is asked ([335f40f](https://github.com/nexow-ai/quantika/commit/335f40fcb1e1c189fc499b44095d921c4d82b287))
* **data:** rank the library's markets for a name or a symbol ([9db5871](https://github.com/nexow-ai/quantika/commit/9db587126f977b8517d0132bd73a665c384439c4))

### Bug Fixes

* **cli:** keep the library's spelling of a typed symbol ([f75266e](https://github.com/nexow-ai/quantika/commit/f75266ef977b6532daaab38716423c31cd2b272b))

### Documentation

* **data:** say how best ranks without linking a private item ([726b100](https://github.com/nexow-ai/quantika/commit/726b10053b4cf053cb803e0f5d3006b4223cd61d))
* finding markets by name, and the menu inside a pane ([7aad064](https://github.com/nexow-ai/quantika/commit/7aad064d9ff720f3bea1be534177f8d70b705f45))

### Tests

* **cli:** open the sample account at noon ([7bc95e2](https://github.com/nexow-ai/quantika/commit/7bc95e25c6b9f5ef04e3458d511907085568eeeb))

## [0.51.0](https://github.com/nexow-ai/quantika/compare/v0.50.0...v0.51.0) (2026-12-26)

### Features

* **cli:** a crosshair that follows the mouse over charts ([81b2897](https://github.com/nexow-ai/quantika/commit/81b2897789f29c1ecc3015cd0978d89ef62fc2e9))
* **desktop:** lines drawn over the picture, as a tab asks ([fd7f7a6](https://github.com/nexow-ai/quantika/commit/fd7f7a687cbd3d856e06f85e6621cc8a162fdf8e))

### Bug Fixes

* **cli:** say a stopped Tailscale is off, not that it has no exit nodes ([88ea866](https://github.com/nexow-ai/quantika/commit/88ea866e93469a5015ee800965c732550fbc384c))

### Documentation

* the chart's crosshair ([2a3198a](https://github.com/nexow-ai/quantika/commit/2a3198a43caa67cb20ec2b2734f2e852bc06d01d))

## [0.51.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.51.0-dev.1...v0.51.0-dev.2) (2026-12-26)

### Bug Fixes

* **cli:** say a stopped Tailscale is off, not that it has no exit nodes ([88ea866](https://github.com/nexow-ai/quantika/commit/88ea866e93469a5015ee800965c732550fbc384c))

## [0.51.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.50.0...v0.51.0-dev.1) (2026-12-26)

### Features

* **cli:** a crosshair that follows the mouse over charts ([81b2897](https://github.com/nexow-ai/quantika/commit/81b2897789f29c1ecc3015cd0978d89ef62fc2e9))
* **desktop:** lines drawn over the picture, as a tab asks ([fd7f7a6](https://github.com/nexow-ai/quantika/commit/fd7f7a687cbd3d856e06f85e6621cc8a162fdf8e))

### Documentation

* the chart's crosshair ([2a3198a](https://github.com/nexow-ai/quantika/commit/2a3198a43caa67cb20ec2b2734f2e852bc06d01d))

## [0.50.0](https://github.com/nexow-ai/quantika/compare/v0.49.0...v0.50.0) (2026-12-26)

### Features

* **cli:** a VPN pane for free, paid and your own VPNs ([9aacfac](https://github.com/nexow-ai/quantika/commit/9aacfacfb3f6ff00f6d43e2a928e6f9ea6ce869b))
* **cli:** one Agent pane for every coding agent ([d28b9fe](https://github.com/nexow-ai/quantika/commit/d28b9fec8ceba1393a4e3f2d1a78579ee5089435))

### Documentation

* the Agent pane in the app guide, README and site ([5631e44](https://github.com/nexow-ai/quantika/commit/5631e44ea25ca01130c73bdadeae9f95388df7f6))
* the VPN pane in the app guide, README and SECURITY.md ([995e0bf](https://github.com/nexow-ai/quantika/commit/995e0bfda155db61eb80ab74dc628c8821c67cc3))

## [0.50.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.49.0...v0.50.0-dev.1) (2026-12-26)

### Features

* **cli:** a VPN pane for free, paid and your own VPNs ([9aacfac](https://github.com/nexow-ai/quantika/commit/9aacfacfb3f6ff00f6d43e2a928e6f9ea6ce869b))
* **cli:** one Agent pane for every coding agent ([d28b9fe](https://github.com/nexow-ai/quantika/commit/d28b9fec8ceba1393a4e3f2d1a78579ee5089435))

### Documentation

* the Agent pane in the app guide, README and site ([5631e44](https://github.com/nexow-ai/quantika/commit/5631e44ea25ca01130c73bdadeae9f95388df7f6))
* the VPN pane in the app guide, README and SECURITY.md ([995e0bf](https://github.com/nexow-ai/quantika/commit/995e0bfda155db61eb80ab74dc628c8821c67cc3))

## [0.49.0](https://github.com/nexow-ai/quantika/compare/v0.48.0...v0.49.0) (2026-12-26)

### Features

* **cli:** the ORDER SURFACE ([f3d9c18](https://github.com/nexow-ai/quantika/commit/f3d9c187144dd4372a2eeabe2b9d2941ffe1be68))
* **cli:** the TRADE SURFACE ([89e8504](https://github.com/nexow-ai/quantika/commit/89e85040bd3f0163d7856d302160afa61ebdc920))
* **data:** OANDA price tiers as a thin book ([d17f62a](https://github.com/nexow-ai/quantika/commit/d17f62a88123ac7d5d6eafd46dfa4e0be7f10966))

### Documentation

* OANDA's price tiers as its book ([35d1fc8](https://github.com/nexow-ai/quantika/commit/35d1fc83f0d14077e91e2347a3842e50f0d6cac8))
* the Order Surface pane ([8b51759](https://github.com/nexow-ai/quantika/commit/8b51759672e589860dca3f3b74a345795f70a1b9))
* the Trade Surface pane ([55e52e6](https://github.com/nexow-ai/quantika/commit/55e52e6f267a0610adf27a034f79b6f5ccf87c4d))

## [0.49.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.49.0-dev.2...v0.49.0-dev.3) (2026-12-26)

### Features

* **data:** OANDA price tiers as a thin book ([d17f62a](https://github.com/nexow-ai/quantika/commit/d17f62a88123ac7d5d6eafd46dfa4e0be7f10966))

### Documentation

* OANDA's price tiers as its book ([35d1fc8](https://github.com/nexow-ai/quantika/commit/35d1fc83f0d14077e91e2347a3842e50f0d6cac8))

## [0.49.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.49.0-dev.1...v0.49.0-dev.2) (2026-12-26)

### Features

* **cli:** the TRADE SURFACE ([89e8504](https://github.com/nexow-ai/quantika/commit/89e85040bd3f0163d7856d302160afa61ebdc920))

### Documentation

* the Trade Surface pane ([55e52e6](https://github.com/nexow-ai/quantika/commit/55e52e6f267a0610adf27a034f79b6f5ccf87c4d))

## [0.49.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.48.0...v0.49.0-dev.1) (2026-12-26)

### Features

* **cli:** the ORDER SURFACE ([f3d9c18](https://github.com/nexow-ai/quantika/commit/f3d9c187144dd4372a2eeabe2b9d2941ffe1be68))

### Documentation

* the Order Surface pane ([8b51759](https://github.com/nexow-ai/quantika/commit/8b51759672e589860dca3f3b74a345795f70a1b9))

## [0.48.0](https://github.com/nexow-ai/quantika/compare/v0.47.1...v0.48.0) (2026-12-26)

### Features

* **data:** Deribit books and trades, keyless ([6e082af](https://github.com/nexow-ai/quantika/commit/6e082af3c4a6fe01f049c4f06933800ad3e2cee5))
* **run:** the tape follows Deribit's contracts ([4ca2488](https://github.com/nexow-ai/quantika/commit/4ca24880f4e2a49225624b7d45e49979f433501f))

### Bug Fixes

* **kwami:** Cartesia speaks without a voice id typed in ([8f68a16](https://github.com/nexow-ai/quantika/commit/8f68a160ab762b16dafabe9cd75124a12450be2e))

### Documentation

* Deribit's live trades and order books ([6f0bc6c](https://github.com/nexow-ai/quantika/commit/6f0bc6c75082965728a69960c92701dff64061c9))

## [0.48.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.47.1...v0.48.0-dev.1) (2026-12-26)

### Features

* **data:** Deribit books and trades, keyless ([6e082af](https://github.com/nexow-ai/quantika/commit/6e082af3c4a6fe01f049c4f06933800ad3e2cee5))
* **run:** the tape follows Deribit's contracts ([4ca2488](https://github.com/nexow-ai/quantika/commit/4ca24880f4e2a49225624b7d45e49979f433501f))

### Bug Fixes

* **kwami:** Cartesia speaks without a voice id typed in ([8f68a16](https://github.com/nexow-ai/quantika/commit/8f68a160ab762b16dafabe9cd75124a12450be2e))

### Documentation

* Deribit's live trades and order books ([6f0bc6c](https://github.com/nexow-ai/quantika/commit/6f0bc6c75082965728a69960c92701dff64061c9))

## [0.47.1](https://github.com/nexow-ai/quantika/compare/v0.47.0...v0.47.1) (2026-12-26)

### Bug Fixes

* **data:** find what Binance's options were settled at ([f88d127](https://github.com/nexow-ai/quantika/commit/f88d127ba44cb55601b9a5868fb47a294b0bb60c))
* **data:** settle what ended while nobody looked for days ([bdaf490](https://github.com/nexow-ai/quantika/commit/bdaf4908c95eb414af44e7cfe456e0e22e2f95d7))
* **run:** don't ask for the price of an option that's over ([1412d73](https://github.com/nexow-ai/quantika/commit/1412d73095525dc11c6cdeba7bde04b14c39d099))

## [0.47.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.47.0...v0.47.1-dev.1) (2026-12-26)

### Bug Fixes

* **data:** find what Binance's options were settled at ([f88d127](https://github.com/nexow-ai/quantika/commit/f88d127ba44cb55601b9a5868fb47a294b0bb60c))
* **data:** settle what ended while nobody looked for days ([bdaf490](https://github.com/nexow-ai/quantika/commit/bdaf4908c95eb414af44e7cfe456e0e22e2f95d7))
* **run:** don't ask for the price of an option that's over ([1412d73](https://github.com/nexow-ai/quantika/commit/1412d73095525dc11c6cdeba7bde04b14c39d099))

## [0.47.0](https://github.com/nexow-ai/quantika/compare/v0.46.0...v0.47.0) (2026-12-26)

### Features

* **broker:** accounts whose clock stands in the past ([d93b9ed](https://github.com/nexow-ai/quantika/commit/d93b9eda443eca9bbbcf05b753e7142182cbfce0))
* **broker:** challenge accounts, won by making 10% and lost by losing too much ([28c1ffd](https://github.com/nexow-ai/quantika/commit/28c1ffd0ed8667ca868128ed1e7bb10026160d6b))
* **cli:** open a challenge, and see how much is to go and may be lost ([625d7db](https://github.com/nexow-ai/quantika/commit/625d7db16d8729fa9aa61cce02b5758916d4bb09))
* **cli:** pick an account for a live run in its form ([2235363](https://github.com/nexow-ai/quantika/commit/22353634d0afd0d15b02a2b8c886aad8db358e0f))
* **cli:** play the past in the Replay pane, with its account on the chart ([c0c95cd](https://github.com/nexow-ai/quantika/commit/c0c95cdc469c4a0fc0408f1560da71dd1d4f6f13))
* **cli:** the Performance and Records tabs of Account ([20c60b8](https://github.com/nexow-ai/quantika/commit/20c60b8012f462dcdd93a06615ed103ba72fd55b))
* **run:** how an account did, next to the S&P 500 ([12f565b](https://github.com/nexow-ai/quantika/commit/12f565b34580863a2017438253a7fb9f05168a06))
* **run:** let strategies trade an account of virtual money ([678928b](https://github.com/nexow-ai/quantika/commit/678928b81f14f83b888f33ce073fd76adbe9168b))
* **run:** trade the past from any day, a bar at a time ([4f0e159](https://github.com/nexow-ai/quantika/commit/4f0e159ca64c3d84f0badea8cbf13bc6c4c7afec))

### Bug Fixes

* **data:** leave out a late market's bar until its last prices are in ([77f0834](https://github.com/nexow-ai/quantika/commit/77f0834df348439ba328e6df43241bfe600cd231))
* **data:** read the central banks' rates from the file that's here ([b0b3f84](https://github.com/nexow-ai/quantika/commit/b0b3f844e1e1956f2ed780a29945bc3dba6f3255))
* **engine:** let a live run start again on what it bought up to its limit ([4fd048f](https://github.com/nexow-ai/quantika/commit/4fd048f252f912429745418beea85479fc229a6a))
* write a loss of less than a cent as 0.00, not -0.00 ([c770aaf](https://github.com/nexow-ai/quantika/commit/c770aaf4abdb6c5b3c1032f6801a676b916e9e2e))

### Code Refactoring

* **data:** share the loop that asks for closed bars ([a2d0843](https://github.com/nexow-ai/quantika/commit/a2d08432774c761e5d98daf8ca0d09ec56ebd5f9))

### Documentation

* how a challenge is won and lost ([560d75b](https://github.com/nexow-ai/quantika/commit/560d75b8aac1005f61867427b2a38b249165b6ad))
* how a strategy trades an account of virtual money ([eec71c7](https://github.com/nexow-ai/quantika/commit/eec71c773e1d1437834714c5a7505bfcf93d114f))
* how an account's return, falls and records are counted ([8dd4982](https://github.com/nexow-ai/quantika/commit/8dd4982f1c6db2e18aa2424229465a1c8fd33327))
* how the past is traded ([2b9c37f](https://github.com/nexow-ai/quantika/commit/2b9c37fa86183a52272ffdee94b4524051a2a09a))

## [0.47.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.47.0-dev.3...v0.47.0-dev.4) (2026-12-26)

### Features

* **cli:** pick an account for a live run in its form ([2235363](https://github.com/nexow-ai/quantika/commit/22353634d0afd0d15b02a2b8c886aad8db358e0f))
* **run:** let strategies trade an account of virtual money ([678928b](https://github.com/nexow-ai/quantika/commit/678928b81f14f83b888f33ce073fd76adbe9168b))

### Bug Fixes

* **data:** leave out a late market's bar until its last prices are in ([77f0834](https://github.com/nexow-ai/quantika/commit/77f0834df348439ba328e6df43241bfe600cd231))
* **engine:** let a live run start again on what it bought up to its limit ([4fd048f](https://github.com/nexow-ai/quantika/commit/4fd048f252f912429745418beea85479fc229a6a))
* write a loss of less than a cent as 0.00, not -0.00 ([c770aaf](https://github.com/nexow-ai/quantika/commit/c770aaf4abdb6c5b3c1032f6801a676b916e9e2e))

### Code Refactoring

* **data:** share the loop that asks for closed bars ([a2d0843](https://github.com/nexow-ai/quantika/commit/a2d08432774c761e5d98daf8ca0d09ec56ebd5f9))

### Documentation

* how a strategy trades an account of virtual money ([eec71c7](https://github.com/nexow-ai/quantika/commit/eec71c773e1d1437834714c5a7505bfcf93d114f))

## [0.47.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.47.0-dev.2...v0.47.0-dev.3) (2026-12-26)

### Features

* **broker:** accounts whose clock stands in the past ([d93b9ed](https://github.com/nexow-ai/quantika/commit/d93b9eda443eca9bbbcf05b753e7142182cbfce0))
* **cli:** play the past in the Replay pane, with its account on the chart ([c0c95cd](https://github.com/nexow-ai/quantika/commit/c0c95cdc469c4a0fc0408f1560da71dd1d4f6f13))
* **run:** trade the past from any day, a bar at a time ([4f0e159](https://github.com/nexow-ai/quantika/commit/4f0e159ca64c3d84f0badea8cbf13bc6c4c7afec))

### Bug Fixes

* **data:** read the central banks' rates from the file that's here ([b0b3f84](https://github.com/nexow-ai/quantika/commit/b0b3f844e1e1956f2ed780a29945bc3dba6f3255))

### Documentation

* how the past is traded ([2b9c37f](https://github.com/nexow-ai/quantika/commit/2b9c37fa86183a52272ffdee94b4524051a2a09a))

## [0.47.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.47.0-dev.1...v0.47.0-dev.2) (2026-12-26)

### Features

* **broker:** challenge accounts, won by making 10% and lost by losing too much ([28c1ffd](https://github.com/nexow-ai/quantika/commit/28c1ffd0ed8667ca868128ed1e7bb10026160d6b))
* **cli:** open a challenge, and see how much is to go and may be lost ([625d7db](https://github.com/nexow-ai/quantika/commit/625d7db16d8729fa9aa61cce02b5758916d4bb09))

### Documentation

* how a challenge is won and lost ([560d75b](https://github.com/nexow-ai/quantika/commit/560d75b8aac1005f61867427b2a38b249165b6ad))

## [0.47.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.46.0...v0.47.0-dev.1) (2026-12-26)

### Features

* **cli:** the Performance and Records tabs of Account ([20c60b8](https://github.com/nexow-ai/quantika/commit/20c60b8012f462dcdd93a06615ed103ba72fd55b))
* **run:** how an account did, next to the S&P 500 ([12f565b](https://github.com/nexow-ai/quantika/commit/12f565b34580863a2017438253a7fb9f05168a06))

### Documentation

* how an account's return, falls and records are counted ([8dd4982](https://github.com/nexow-ai/quantika/commit/8dd4982f1c6db2e18aa2424229465a1c8fd33327))

## [0.46.0](https://github.com/nexow-ai/quantika/compare/v0.45.0...v0.46.0) (2026-12-26)

### Features

* **broker:** futures, settled every night until they expire ([d33483e](https://github.com/nexow-ai/quantika/commit/d33483e9d8c4427331c90edf098e9a020e501533))
* **broker:** options on coins, and prediction markets' answers ([2e0f5cf](https://github.com/nexow-ai/quantika/commit/2e0f5cfabca0a3d67e427fe1d261486dec2ce9f9))
* **broker:** options, bought and sold, exercised as they end ([9cc106b](https://github.com/nexow-ai/quantika/commit/9cc106b7b8dc05847d99604ece27eff196cc3225))
* **broker:** perpetuals, with the funding their holders pay each other ([21f4bdb](https://github.com/nexow-ai/quantika/commit/21f4bdb7fd5c87ff0ab556b7752b824d85205799))
* **broker:** the price at which each position's margin runs out ([390faec](https://github.com/nexow-ai/quantika/commit/390faecb432fb3c8536b1dd5b7b04e6172f50b9a))
* **cli:** an order on a perpetual shows its last funding ([4a2c35f](https://github.com/nexow-ai/quantika/commit/4a2c35f62e720649f30327f1bc535ade265bab0b))
* **cli:** an order on a question says what it costs and pays ([108c41d](https://github.com/nexow-ai/quantika/commit/108c41d03a4ca7a3b151ab21dc993b16f92a6630))
* **cli:** buy and sell from the options chain with b ([538a58f](https://github.com/nexow-ai/quantika/commit/538a58f9b644c63e83d304a7b6b08089b187f604))
* **cli:** futures in the order ticket and in Account ([1d91cb2](https://github.com/nexow-ai/quantika/commit/1d91cb2703ef3ed932bd768d2320d69fe12377d8))
* **cli:** the close-out price of each position, and closing all on a market ([09532d0](https://github.com/nexow-ai/quantika/commit/09532d00e25fced88d5e1daac687981b304ac873))
* **data:** options on coins and questions as they are now, and what they paid ([e52578f](https://github.com/nexow-ai/quantika/commit/e52578f856ed93fd157eefc86fca439b9c4c2d3e))
* **data:** perpetuals at Binance, Hyperliquid and Deribit: marks, leverage and funding ([e8a0291](https://github.com/nexow-ai/quantika/commit/e8a029188856f012dba0c0c9932b93c6709327cd))
* **data:** the months of a future ([dccc689](https://github.com/nexow-ai/quantika/commit/dccc6899fc927c39c9aa3dd31b29b60ad6cd3bf1))
* **data:** what a US option's symbol says, and its price between bid and ask ([63cc7f9](https://github.com/nexow-ai/quantika/commit/63cc7f9fa986058ad799a4ef5b2698076409ef36))

### Documentation

* trading futures, and what a CFD on one does as they expire ([c69c3ec](https://github.com/nexow-ai/quantika/commit/c69c3ec38ea82276617203455d916ee07dfff642))
* trading options on coins and prediction markets ([6dab0bb](https://github.com/nexow-ai/quantika/commit/6dab0bbae62a48a16c975e423ad86ef0c827b312))
* trading options, what selling them ties up and how they end ([4fc2bdd](https://github.com/nexow-ai/quantika/commit/4fc2bdd5711c2738ac3c6c81d2bee43ff158f4f3))
* trading perpetuals and their funding ([94b8ed7](https://github.com/nexow-ai/quantika/commit/94b8ed7c149f1221ef73f7b74abd90ed5e8fa354))
* when a margin runs out, and what closes together ([7960c0b](https://github.com/nexow-ai/quantika/commit/7960c0bbbd8a8f73ce85e82a3928cd221db67ab0))

### Chores

* merge main into dev ([d9d39fe](https://github.com/nexow-ai/quantika/commit/d9d39fe354cd8b34618edcb6576b8b08269591df))

## [0.46.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.46.0-dev.3...v0.46.0-dev.4) (2026-12-26)

### Features

* **broker:** the price at which each position's margin runs out ([390faec](https://github.com/nexow-ai/quantika/commit/390faecb432fb3c8536b1dd5b7b04e6172f50b9a))
* **cli:** the close-out price of each position, and closing all on a market ([09532d0](https://github.com/nexow-ai/quantika/commit/09532d00e25fced88d5e1daac687981b304ac873))

### Documentation

* when a margin runs out, and what closes together ([7960c0b](https://github.com/nexow-ai/quantika/commit/7960c0bbbd8a8f73ce85e82a3928cd221db67ab0))

## [0.46.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.46.0-dev.2...v0.46.0-dev.3) (2026-12-26)

### Features

* **broker:** options on coins, and prediction markets' answers ([2e0f5cf](https://github.com/nexow-ai/quantika/commit/2e0f5cfabca0a3d67e427fe1d261486dec2ce9f9))
* **broker:** perpetuals, with the funding their holders pay each other ([21f4bdb](https://github.com/nexow-ai/quantika/commit/21f4bdb7fd5c87ff0ab556b7752b824d85205799))
* **cli:** an order on a perpetual shows its last funding ([4a2c35f](https://github.com/nexow-ai/quantika/commit/4a2c35f62e720649f30327f1bc535ade265bab0b))
* **cli:** an order on a question says what it costs and pays ([108c41d](https://github.com/nexow-ai/quantika/commit/108c41d03a4ca7a3b151ab21dc993b16f92a6630))
* **data:** options on coins and questions as they are now, and what they paid ([e52578f](https://github.com/nexow-ai/quantika/commit/e52578f856ed93fd157eefc86fca439b9c4c2d3e))
* **data:** perpetuals at Binance, Hyperliquid and Deribit: marks, leverage and funding ([e8a0291](https://github.com/nexow-ai/quantika/commit/e8a029188856f012dba0c0c9932b93c6709327cd))

### Documentation

* trading options on coins and prediction markets ([6dab0bb](https://github.com/nexow-ai/quantika/commit/6dab0bbae62a48a16c975e423ad86ef0c827b312))
* trading perpetuals and their funding ([94b8ed7](https://github.com/nexow-ai/quantika/commit/94b8ed7c149f1221ef73f7b74abd90ed5e8fa354))

## [0.46.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.46.0-dev.1...v0.46.0-dev.2) (2026-12-26)

### Features

* **broker:** options, bought and sold, exercised as they end ([9cc106b](https://github.com/nexow-ai/quantika/commit/9cc106b7b8dc05847d99604ece27eff196cc3225))
* **cli:** buy and sell from the options chain with b ([538a58f](https://github.com/nexow-ai/quantika/commit/538a58f9b644c63e83d304a7b6b08089b187f604))
* **data:** what a US option's symbol says, and its price between bid and ask ([63cc7f9](https://github.com/nexow-ai/quantika/commit/63cc7f9fa986058ad799a4ef5b2698076409ef36))

### Documentation

* trading options, what selling them ties up and how they end ([4fc2bdd](https://github.com/nexow-ai/quantika/commit/4fc2bdd5711c2738ac3c6c81d2bee43ff158f4f3))

## [0.46.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.45.1-dev.1...v0.46.0-dev.1) (2026-12-26)

### Features

* **broker:** futures, settled every night until they expire ([d33483e](https://github.com/nexow-ai/quantika/commit/d33483e9d8c4427331c90edf098e9a020e501533))
* **cli:** futures in the order ticket and in Account ([1d91cb2](https://github.com/nexow-ai/quantika/commit/1d91cb2703ef3ed932bd768d2320d69fe12377d8))
* **data:** the months of a future ([dccc689](https://github.com/nexow-ai/quantika/commit/dccc6899fc927c39c9aa3dd31b29b60ad6cd3bf1))

### Documentation

* trading futures, and what a CFD on one does as they expire ([c69c3ec](https://github.com/nexow-ai/quantika/commit/c69c3ec38ea82276617203455d916ee07dfff642))

## [0.45.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.45.0...v0.45.1-dev.1) (2026-12-26)

### Chores

* merge main into dev ([d9d39fe](https://github.com/nexow-ai/quantika/commit/d9d39fe354cd8b34618edcb6576b8b08269591df))

## [0.45.0](https://github.com/nexow-ai/quantika/compare/v0.44.0...v0.45.0) (2026-12-26)

### Features

* **cli:** keys for Kwami's other voices: Cartesia, Deepgram, OpenAI and Gemini ([ac1dc17](https://github.com/nexow-ai/quantika/commit/ac1dc176a961d8e576145e0123364ad2c310a33a))
* **kwami:** it speaks with Cartesia, Deepgram, OpenAI or Gemini, and hears with Deepgram ([a0ca618](https://github.com/nexow-ai/quantika/commit/a0ca61875d47e4345e58c4733f11f3f90de2936d))

### Chores

* merge main into dev ([9ce3720](https://github.com/nexow-ai/quantika/commit/9ce372060dd9891e37101faa0254728d13480dc4))

## [0.45.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.44.0...v0.45.0-dev.1) (2026-12-26)

### Features

* **cli:** keys for Kwami's other voices: Cartesia, Deepgram, OpenAI and Gemini ([ac1dc17](https://github.com/nexow-ai/quantika/commit/ac1dc176a961d8e576145e0123364ad2c310a33a))
* **kwami:** it speaks with Cartesia, Deepgram, OpenAI or Gemini, and hears with Deepgram ([a0ca618](https://github.com/nexow-ai/quantika/commit/a0ca61875d47e4345e58c4733f11f3f90de2936d))

### Chores

* merge main into dev ([9ce3720](https://github.com/nexow-ai/quantika/commit/9ce372060dd9891e37101faa0254728d13480dc4))

## [0.44.0](https://github.com/nexow-ai/quantika/compare/v0.43.0...v0.44.0) (2026-12-26)

### Features

* **broker:** try an order on an account before it's placed ([b1b3927](https://github.com/nexow-ai/quantika/commit/b1b3927931ac315e4731e2ed6459ad2f5a44761d))
* **broker:** what an account has to watch, and whether agents may trade it ([01789b8](https://github.com/nexow-ai/quantika/commit/01789b8722bd46a3be99e9c39d02de159b92077b))
* **cli:** a listed choice the schema doesn't name shows its owner's name for it ([bc8a8c6](https://github.com/nexow-ai/quantika/commit/bc8a8c6b207aa6fa556d79ef4d576e1dad745fee))
* **cli:** a panel of settings in tabs, drawn from a schema ([0b43650](https://github.com/nexow-ai/quantika/commit/0b43650c67d45d77966701f0c77190c23747eeda))
* **cli:** a Trade desk, which new projects start on ([46d6cd7](https://github.com/nexow-ai/quantika/commit/46d6cd7cd22310bf03c584aaeecb21072ad5ccc9))
* **cli:** an order ticket, opened with b or F2 ([4851ad3](https://github.com/nexow-ai/quantika/commit/4851ad386683fdcf9f203f68fd34ee2bef8f8918))
* **cli:** commands and agents trade an account once its user says yes ([be37336](https://github.com/nexow-ai/quantika/commit/be37336e0cde1876433abb8844d10583d2b6a981))
* **cli:** draw an account's positions, orders and fills on charts ([7be62ed](https://github.com/nexow-ai/quantika/commit/7be62edbbe696aa3d63ed541c84f6b55f824827b))
* **cli:** list the accounts of virtual money in the Portfolio ([10f9ec0](https://github.com/nexow-ai/quantika/commit/10f9ec06ad7aca3b3d2ae45d76545fbd875e2b35))
* **cli:** listed choices and actions in the settings panel ([421e4de](https://github.com/nexow-ai/quantika/commit/421e4de6acbd8fd73974504cfc2449dc7aaaf24f))
* **cli:** one live feed per symbol, shared by every pane ([91fac77](https://github.com/nexow-ai/quantika/commit/91fac77f22faaa95af0aa276120dde5d7317f8d3))
* **cli:** tell when an order fills, and what happened while the app was closed ([b14f6a8](https://github.com/nexow-ai/quantika/commit/b14f6a8de9730c27e0cc0831c76cb335a98048df))
* **cli:** the Account pane for accounts of virtual money ([b9a78f6](https://github.com/nexow-ai/quantika/commit/b9a78f6dcb092244a3dfa44491d33f7c00cd4878))
* **cli:** the Order Book pane ([a799624](https://github.com/nexow-ai/quantika/commit/a799624f6de49c47626baf346da36b11b72d26f0))
* **data:** prices of many pairs and pools at once, and an exchange's clock ([1c3beeb](https://github.com/nexow-ai/quantika/commit/1c3beebe614f5ad182da26e2589f6c7e126c3ffa))
* **kwami:** a Mouse tab: clicks, drag, touch ripples and pointer follow ([f80f9b5](https://github.com/nexow-ai/quantika/commit/f80f9b5b22c272ed8989fb8904f2b09500aa4140))
* **kwami:** a Scene tab: pictures, videos, HDRIs, overlays and stars ([7c375d3](https://github.com/nexow-ai/quantika/commit/7c375d3147dc3b5669b9a12b85f7be0e1d3fb48d))
* **kwami:** a Soul tab: 26 souls, emotions, charter, brain and soul files ([6caf366](https://github.com/nexow-ai/quantika/commit/6caf366923e64ce19d1e2b1648340df36032e43f))
* **kwami:** a Voice tab: every voice of the three apps and the account's, tuning and conversation ([db7d130](https://github.com/nexow-ai/quantika/commit/db7d130a9b31af18a2bb952e1d9f5cee4aa057eb))
* **kwami:** every setting of all six avatars on F2, with 80 templates ([5295081](https://github.com/nexow-ai/quantika/commit/52950813437135ea5e895fd768779001bae73783))
* **kwami:** Hey Kwami wakes it, and talking over it stops it ([1c64a3a](https://github.com/nexow-ai/quantika/commit/1c64a3abc906cc9b38b80b4616a6bbca40149dc8))
* **kwami:** several Kwamis saved by name, each its look, voice and soul ([4861050](https://github.com/nexow-ai/quantika/commit/48610508ae04200b87d5b52af1f98d842a23ed20))
* **run:** close a position by how it's held ([b71d6e0](https://github.com/nexow-ai/quantika/commit/b71d6e0eb696fafd2b5bec7af167fbef9fc4e5b8))
* **run:** say when a market closes, or is expected to open ([7f934fc](https://github.com/nexow-ai/quantika/commit/7f934fc2a0f29efc3f6b55918862fcbbfef82ede))
* **run:** trade every market with virtual money, from the command line ([962b4bf](https://github.com/nexow-ai/quantika/commit/962b4bf97bedc88ad4b4cb8b89b1896b52ac0e0e))

### Bug Fixes

* **broker:** a dividend told of late leaves an old day's value as it was ([2c118fe](https://github.com/nexow-ai/quantika/commit/2c118fed666f11c014b0a55436459312f7e1e6dc))
* **broker:** fill an order on a shut market at the next session's price ([59dd2f3](https://github.com/nexow-ai/quantika/commit/59dd2f3af0b5350ff573d5a19f6237629c8f6899))
* **cli:** a pane keeps its link when another market opens in it ([92008ba](https://github.com/nexow-ai/quantika/commit/92008ba2662c06b605707511a86515044718b857))
* **cli:** fit the order ticket's figures in a narrow pane ([de2d9f9](https://github.com/nexow-ai/quantika/commit/de2d9f9cd297aad608f648ae4b58d81dbe6c20f8))
* **data:** Bulgaria pays in euros ([8ca4c65](https://github.com/nexow-ai/quantika/commit/8ca4c656e5ff7a6488d182fd38c3ca7494cf17f9))
* **data:** keep Hyperliquid's book whole between its streamed books ([bc55f22](https://github.com/nexow-ai/quantika/commit/bc55f22daab61892d16558b193f57d533c2aa43e))
* **kwami:** a face's Chrome folder is taken away once its Quantika ends ([7f65d08](https://github.com/nexow-ai/quantika/commit/7f65d080c69e6f882246fb44b5ae10bdb201b66a))

### Code Refactoring

* **cli:** let a form's field be typed in and drawn on its own ([6753c95](https://github.com/nexow-ai/quantika/commit/6753c95c3edcfa8e8742df96589c9a2673763774))
* **cli:** what the socket asked is known to the panes ([0a98a38](https://github.com/nexow-ai/quantika/commit/0a98a38556833027f8b491d122ce575633f14e03))
* **run:** build an order from its words apart from sending it ([57db7be](https://github.com/nexow-ai/quantika/commit/57db7be401a4c69b4bc850992b237b50da51931d))

### Documentation

* accounts of virtual money, their commands and who may trade them ([dac32ba](https://github.com/nexow-ai/quantika/commit/dac32ba7e213c3a2fc7c7d72d3d0634b5b4459a8))
* buying and selling from the order ticket ([28ba3a5](https://github.com/nexow-ai/quantika/commit/28ba3a5cfd2e5629de820485ab61f1bbfdb93853))
* how trading with virtual money works ([0e9a5c0](https://github.com/nexow-ai/quantika/commit/0e9a5c07a792e416fbd2bfdace10a538b7448dd0))
* the Account pane, the footer's account and how agents get to trade it ([a7eca07](https://github.com/nexow-ai/quantika/commit/a7eca078e5999bb41326d47a429a960ee03843a0))

### Chores

* merge main into dev ([da44ad7](https://github.com/nexow-ai/quantika/commit/da44ad7009786fcf07387d197d4f037b72c3d9d5))

## [0.44.0-dev.10](https://github.com/nexow-ai/quantika/compare/v0.44.0-dev.9...v0.44.0-dev.10) (2026-12-26)

### Features

* **cli:** a Trade desk, which new projects start on ([46d6cd7](https://github.com/nexow-ai/quantika/commit/46d6cd7cd22310bf03c584aaeecb21072ad5ccc9))
* **cli:** draw an account's positions, orders and fills on charts ([7be62ed](https://github.com/nexow-ai/quantika/commit/7be62edbbe696aa3d63ed541c84f6b55f824827b))
* **cli:** list the accounts of virtual money in the Portfolio ([10f9ec0](https://github.com/nexow-ai/quantika/commit/10f9ec06ad7aca3b3d2ae45d76545fbd875e2b35))
* **cli:** tell when an order fills, and what happened while the app was closed ([b14f6a8](https://github.com/nexow-ai/quantika/commit/b14f6a8de9730c27e0cc0831c76cb335a98048df))
* **kwami:** Hey Kwami wakes it, and talking over it stops it ([1c64a3a](https://github.com/nexow-ai/quantika/commit/1c64a3abc906cc9b38b80b4616a6bbca40149dc8))

### Bug Fixes

* **cli:** a pane keeps its link when another market opens in it ([92008ba](https://github.com/nexow-ai/quantika/commit/92008ba2662c06b605707511a86515044718b857))
* **cli:** fit the order ticket's figures in a narrow pane ([de2d9f9](https://github.com/nexow-ai/quantika/commit/de2d9f9cd297aad608f648ae4b58d81dbe6c20f8))
* **kwami:** a face's Chrome folder is taken away once its Quantika ends ([7f65d08](https://github.com/nexow-ai/quantika/commit/7f65d080c69e6f882246fb44b5ae10bdb201b66a))

### Code Refactoring

* **cli:** what the socket asked is known to the panes ([0a98a38](https://github.com/nexow-ai/quantika/commit/0a98a38556833027f8b491d122ce575633f14e03))

### Documentation

* how trading with virtual money works ([0e9a5c0](https://github.com/nexow-ai/quantika/commit/0e9a5c07a792e416fbd2bfdace10a538b7448dd0))

## [0.44.0-dev.9](https://github.com/nexow-ai/quantika/compare/v0.44.0-dev.8...v0.44.0-dev.9) (2026-12-26)

### Features

* **kwami:** several Kwamis saved by name, each its look, voice and soul ([4861050](https://github.com/nexow-ai/quantika/commit/48610508ae04200b87d5b52af1f98d842a23ed20))

## [0.44.0-dev.8](https://github.com/nexow-ai/quantika/compare/v0.44.0-dev.7...v0.44.0-dev.8) (2026-12-26)

### Features

* **broker:** try an order on an account before it's placed ([b1b3927](https://github.com/nexow-ai/quantika/commit/b1b3927931ac315e4731e2ed6459ad2f5a44761d))
* **cli:** an order ticket, opened with b or F2 ([4851ad3](https://github.com/nexow-ai/quantika/commit/4851ad386683fdcf9f203f68fd34ee2bef8f8918))
* **kwami:** a Soul tab: 26 souls, emotions, charter, brain and soul files ([6caf366](https://github.com/nexow-ai/quantika/commit/6caf366923e64ce19d1e2b1648340df36032e43f))
* **run:** say when a market closes, or is expected to open ([7f934fc](https://github.com/nexow-ai/quantika/commit/7f934fc2a0f29efc3f6b55918862fcbbfef82ede))

### Code Refactoring

* **cli:** let a form's field be typed in and drawn on its own ([6753c95](https://github.com/nexow-ai/quantika/commit/6753c95c3edcfa8e8742df96589c9a2673763774))
* **run:** build an order from its words apart from sending it ([57db7be](https://github.com/nexow-ai/quantika/commit/57db7be401a4c69b4bc850992b237b50da51931d))

### Documentation

* buying and selling from the order ticket ([28ba3a5](https://github.com/nexow-ai/quantika/commit/28ba3a5cfd2e5629de820485ab61f1bbfdb93853))

## [0.44.0-dev.7](https://github.com/nexow-ai/quantika/compare/v0.44.0-dev.6...v0.44.0-dev.7) (2026-12-26)

### Features

* **cli:** a listed choice the schema doesn't name shows its owner's name for it ([bc8a8c6](https://github.com/nexow-ai/quantika/commit/bc8a8c6b207aa6fa556d79ef4d576e1dad745fee))
* **kwami:** a Voice tab: every voice of the three apps and the account's, tuning and conversation ([db7d130](https://github.com/nexow-ai/quantika/commit/db7d130a9b31af18a2bb952e1d9f5cee4aa057eb))

## [0.44.0-dev.6](https://github.com/nexow-ai/quantika/compare/v0.44.0-dev.5...v0.44.0-dev.6) (2026-12-26)

### Features

* **cli:** the Account pane for accounts of virtual money ([b9a78f6](https://github.com/nexow-ai/quantika/commit/b9a78f6dcb092244a3dfa44491d33f7c00cd4878))
* **kwami:** a Mouse tab: clicks, drag, touch ripples and pointer follow ([f80f9b5](https://github.com/nexow-ai/quantika/commit/f80f9b5b22c272ed8989fb8904f2b09500aa4140))
* **run:** close a position by how it's held ([b71d6e0](https://github.com/nexow-ai/quantika/commit/b71d6e0eb696fafd2b5bec7af167fbef9fc4e5b8))

### Bug Fixes

* **broker:** fill an order on a shut market at the next session's price ([59dd2f3](https://github.com/nexow-ai/quantika/commit/59dd2f3af0b5350ff573d5a19f6237629c8f6899))

### Documentation

* the Account pane, the footer's account and how agents get to trade it ([a7eca07](https://github.com/nexow-ai/quantika/commit/a7eca078e5999bb41326d47a429a960ee03843a0))

## [0.44.0-dev.5](https://github.com/nexow-ai/quantika/compare/v0.44.0-dev.4...v0.44.0-dev.5) (2026-12-26)

### Features

* **cli:** listed choices and actions in the settings panel ([421e4de](https://github.com/nexow-ai/quantika/commit/421e4de6acbd8fd73974504cfc2449dc7aaaf24f))
* **kwami:** a Scene tab: pictures, videos, HDRIs, overlays and stars ([7c375d3](https://github.com/nexow-ai/quantika/commit/7c375d3147dc3b5669b9a12b85f7be0e1d3fb48d))

## [0.44.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.44.0-dev.3...v0.44.0-dev.4) (2026-12-26)

### Features

* **cli:** the Order Book pane ([a799624](https://github.com/nexow-ai/quantika/commit/a799624f6de49c47626baf346da36b11b72d26f0))

### Bug Fixes

* **data:** keep Hyperliquid's book whole between its streamed books ([bc55f22](https://github.com/nexow-ai/quantika/commit/bc55f22daab61892d16558b193f57d533c2aa43e))

## [0.44.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.44.0-dev.2...v0.44.0-dev.3) (2026-12-26)

### Features

* **broker:** what an account has to watch, and whether agents may trade it ([01789b8](https://github.com/nexow-ai/quantika/commit/01789b8722bd46a3be99e9c39d02de159b92077b))
* **cli:** commands and agents trade an account once its user says yes ([be37336](https://github.com/nexow-ai/quantika/commit/be37336e0cde1876433abb8844d10583d2b6a981))
* **data:** prices of many pairs and pools at once, and an exchange's clock ([1c3beeb](https://github.com/nexow-ai/quantika/commit/1c3beebe614f5ad182da26e2589f6c7e126c3ffa))
* **run:** trade every market with virtual money, from the command line ([962b4bf](https://github.com/nexow-ai/quantika/commit/962b4bf97bedc88ad4b4cb8b89b1896b52ac0e0e))

### Bug Fixes

* **broker:** a dividend told of late leaves an old day's value as it was ([2c118fe](https://github.com/nexow-ai/quantika/commit/2c118fed666f11c014b0a55436459312f7e1e6dc))
* **data:** Bulgaria pays in euros ([8ca4c65](https://github.com/nexow-ai/quantika/commit/8ca4c656e5ff7a6488d182fd38c3ca7494cf17f9))

### Documentation

* accounts of virtual money, their commands and who may trade them ([dac32ba](https://github.com/nexow-ai/quantika/commit/dac32ba7e213c3a2fc7c7d72d3d0634b5b4459a8))

## [0.44.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.44.0-dev.1...v0.44.0-dev.2) (2026-12-26)

### Features

* **cli:** a panel of settings in tabs, drawn from a schema ([0b43650](https://github.com/nexow-ai/quantika/commit/0b43650c67d45d77966701f0c77190c23747eeda))
* **kwami:** every setting of all six avatars on F2, with 80 templates ([5295081](https://github.com/nexow-ai/quantika/commit/52950813437135ea5e895fd768779001bae73783))

## [0.44.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.43.0...v0.44.0-dev.1) (2026-12-26)

### Features

* **cli:** one live feed per symbol, shared by every pane ([91fac77](https://github.com/nexow-ai/quantika/commit/91fac77f22faaa95af0aa276120dde5d7317f8d3))

### Chores

* merge main into dev ([da44ad7](https://github.com/nexow-ai/quantika/commit/da44ad7009786fcf07387d197d4f037b72c3d9d5))

## [0.43.0](https://github.com/nexow-ai/quantika/compare/v0.42.0...v0.43.0) (2026-12-26)

### Features

* **broker:** accounts with a journal, margin and interest ([c8e894c](https://github.com/nexow-ai/quantika/commit/c8e894c8529c9965116e2eeff509094d51d5992b))
* **broker:** orders, and what the markets do to an account ([eda3211](https://github.com/nexow-ai/quantika/commit/eda3211f63d4cef9b645c8b9707c197f9e550f73))
* **cli:** a Layout setting for full screen over the desktop's bars ([45d64ad](https://github.com/nexow-ai/quantika/commit/45d64ad9e8dc9b08a6f9e2227e3b749764a364de))
* **data:** order books kept in step, and what traded lately ([1df3da4](https://github.com/nexow-ai/quantika/commit/1df3da42c7d05aea777e18b74218178a45c7276b))
* **desktop:** open windows in full screen, unless the settings say not ([ec0e489](https://github.com/nexow-ai/quantika/commit/ec0e48960abd16137d4942528e1bfdb344d5a2d0))
* **run:** the tape prints the order book and what traded lately ([c1ee4a8](https://github.com/nexow-ai/quantika/commit/c1ee4a852cbb34627ad7174c74c6f2634e5a8023))

### Bug Fixes

* **data:** Hyperliquid's builder-deployed perpetuals have prices ([f3b4e40](https://github.com/nexow-ai/quantika/commit/f3b4e40124f762046855fbac745d36a4ddd1aecb))

### Code Refactoring

* **engine:** let others use the rule that fills an order ([26e0c18](https://github.com/nexow-ai/quantika/commit/26e0c18687731199e8fb667e58fc7cb1772d984c))

### Documentation

* say the window opens in full screen, and where to turn it off ([0e496a4](https://github.com/nexow-ai/quantika/commit/0e496a40ddfc53fb780521f6486083d0783c39d7))
* the tape's order books and what traded lately ([b54bf0d](https://github.com/nexow-ai/quantika/commit/b54bf0d73f0829992c67a6fba3dcf4d4dd61bafc))

### Chores

* merge dev into feat/broker ([88432d5](https://github.com/nexow-ai/quantika/commit/88432d5dcd33550d492cc661192d7b234b62f944))
* merge dev into feat/broker ([071872f](https://github.com/nexow-ai/quantika/commit/071872f3e3c2413152148c8e1b02f7a44b0649b9))
* merge main into dev ([9724a41](https://github.com/nexow-ai/quantika/commit/9724a4181dbd7a6c7db94c3c298740cb480dd0f1))

## [0.43.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.43.0-dev.3...v0.43.0-dev.4) (2026-12-26)

### Features

* **cli:** a Layout setting for full screen over the desktop's bars ([45d64ad](https://github.com/nexow-ai/quantika/commit/45d64ad9e8dc9b08a6f9e2227e3b749764a364de))
* **desktop:** open windows in full screen, unless the settings say not ([ec0e489](https://github.com/nexow-ai/quantika/commit/ec0e48960abd16137d4942528e1bfdb344d5a2d0))

### Documentation

* say the window opens in full screen, and where to turn it off ([0e496a4](https://github.com/nexow-ai/quantika/commit/0e496a40ddfc53fb780521f6486083d0783c39d7))

## [0.43.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.43.0-dev.2...v0.43.0-dev.3) (2026-12-26)

### Features

* **data:** order books kept in step, and what traded lately ([1df3da4](https://github.com/nexow-ai/quantika/commit/1df3da42c7d05aea777e18b74218178a45c7276b))
* **run:** the tape prints the order book and what traded lately ([c1ee4a8](https://github.com/nexow-ai/quantika/commit/c1ee4a852cbb34627ad7174c74c6f2634e5a8023))

### Bug Fixes

* **data:** Hyperliquid's builder-deployed perpetuals have prices ([f3b4e40](https://github.com/nexow-ai/quantika/commit/f3b4e40124f762046855fbac745d36a4ddd1aecb))

### Documentation

* the tape's order books and what traded lately ([b54bf0d](https://github.com/nexow-ai/quantika/commit/b54bf0d73f0829992c67a6fba3dcf4d4dd61bafc))

## [0.43.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.43.0-dev.1...v0.43.0-dev.2) (2026-12-25)

### Features

* **broker:** orders, and what the markets do to an account ([eda3211](https://github.com/nexow-ai/quantika/commit/eda3211f63d4cef9b645c8b9707c197f9e550f73))

### Code Refactoring

* **engine:** let others use the rule that fills an order ([26e0c18](https://github.com/nexow-ai/quantika/commit/26e0c18687731199e8fb667e58fc7cb1772d984c))

## [0.43.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.42.0...v0.43.0-dev.1) (2026-12-25)

### Features

* **broker:** accounts with a journal, margin and interest ([c8e894c](https://github.com/nexow-ai/quantika/commit/c8e894c8529c9965116e2eeff509094d51d5992b))

### Chores

* merge dev into feat/broker ([88432d5](https://github.com/nexow-ai/quantika/commit/88432d5dcd33550d492cc661192d7b234b62f944))
* merge dev into feat/broker ([071872f](https://github.com/nexow-ai/quantika/commit/071872f3e3c2413152148c8e1b02f7a44b0649b9))
* merge main into dev ([9724a41](https://github.com/nexow-ai/quantika/commit/9724a4181dbd7a6c7db94c3c298740cb480dd0f1))

## [0.42.0](https://github.com/nexow-ai/quantika/compare/v0.41.0...v0.42.0) (2026-12-25)

### Features

* **data:** raw history with its dividends and splits ([3fac320](https://github.com/nexow-ai/quantika/commit/3fac320792367702ec5257a7f8ec2f1bdedd99ce))
* **kwami:** draw Kwami with the kwami library, in looks and voices to pick ([06dca22](https://github.com/nexow-ai/quantika/commit/06dca22f166306b29ef963755e7025514f2a5418))
* **quote:** name the contract behind a future and when it expires ([0697cd4](https://github.com/nexow-ai/quantika/commit/0697cd4ebfbad195caf8728884e15f4cae13b1be))
* **quote:** say when a price was and whether its market trades ([f82b44a](https://github.com/nexow-ai/quantika/commit/f82b44a9e837a05b996f84359fb815b078181f35))

### Bug Fixes

* **data:** backtest grains in dollars and Kuwait's shares in dinars ([cac507c](https://github.com/nexow-ai/quantika/commit/cac507c51498da82ff33039577bea8b0d879c684))
* **data:** chart the indices Yahoo names no currency for ([c11dbed](https://github.com/nexow-ai/quantika/commit/c11dbedf8262df8bda8dfc94ea3333c64119ddae))

### Performance Improvements

* **data:** ask Yahoo for quotes 500 at a time, and compressed ([5f995c1](https://github.com/nexow-ai/quantika/commit/5f995c18956cc97ddbb3878087b3d89040b92398))

### Documentation

* the roadmap to a worldwide trading platform ([fe80285](https://github.com/nexow-ai/quantika/commit/fe80285e8fd822d0001e2ee2c01880c11bd2600d))

### Build System

* **kwami:** bundle the kwami library with LexDictum's looks ([55d076c](https://github.com/nexow-ai/quantika/commit/55d076c5c18edb0327fc941ccb6827f840c6c6e6))

### Chores

* merge main into dev ([a1d6270](https://github.com/nexow-ai/quantika/commit/a1d627044ff7fe31622aa3e38bd779482d6f704f))

## [0.42.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.42.0-dev.2...v0.42.0-dev.3) (2026-12-25)

### Features

* **kwami:** draw Kwami with the kwami library, in looks and voices to pick ([06dca22](https://github.com/nexow-ai/quantika/commit/06dca22f166306b29ef963755e7025514f2a5418))

### Build System

* **kwami:** bundle the kwami library with LexDictum's looks ([55d076c](https://github.com/nexow-ai/quantika/commit/55d076c5c18edb0327fc941ccb6827f840c6c6e6))

## [0.42.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.42.0-dev.1...v0.42.0-dev.2) (2026-12-25)

### Features

* **data:** raw history with its dividends and splits ([3fac320](https://github.com/nexow-ai/quantika/commit/3fac320792367702ec5257a7f8ec2f1bdedd99ce))
* **quote:** name the contract behind a future and when it expires ([0697cd4](https://github.com/nexow-ai/quantika/commit/0697cd4ebfbad195caf8728884e15f4cae13b1be))

### Bug Fixes

* **data:** backtest grains in dollars and Kuwait's shares in dinars ([cac507c](https://github.com/nexow-ai/quantika/commit/cac507c51498da82ff33039577bea8b0d879c684))

## [0.42.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.41.1-dev.2...v0.42.0-dev.1) (2026-12-25)

### Features

* **quote:** say when a price was and whether its market trades ([f82b44a](https://github.com/nexow-ai/quantika/commit/f82b44a9e837a05b996f84359fb815b078181f35))

### Bug Fixes

* **data:** chart the indices Yahoo names no currency for ([c11dbed](https://github.com/nexow-ai/quantika/commit/c11dbedf8262df8bda8dfc94ea3333c64119ddae))

### Performance Improvements

* **data:** ask Yahoo for quotes 500 at a time, and compressed ([5f995c1](https://github.com/nexow-ai/quantika/commit/5f995c18956cc97ddbb3878087b3d89040b92398))

## [0.41.1-dev.2](https://github.com/nexow-ai/quantika/compare/v0.41.1-dev.1...v0.41.1-dev.2) (2026-12-25)

### Documentation

* the roadmap to a worldwide trading platform ([fe80285](https://github.com/nexow-ai/quantika/commit/fe80285e8fd822d0001e2ee2c01880c11bd2600d))

## [0.41.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.41.0...v0.41.1-dev.1) (2026-12-25)

### Chores

* merge main into dev ([a1d6270](https://github.com/nexow-ai/quantika/commit/a1d627044ff7fe31622aa3e38bd779482d6f704f))

## [0.41.0](https://github.com/nexow-ai/quantika/compare/v0.40.0...v0.41.0) (2026-12-25)

### Features

* **cli:** a Country pane, opened from the globe with c ([14c5201](https://github.com/nexow-ai/quantika/commit/14c52019ea6aaa52fe30732d5bbcc8501b7789ee))
* **cli:** an intelligence brief from the globe ([29196a6](https://github.com/nexow-ai/quantika/commit/29196a6d04536265365cd1f25c802448a567f0b3))
* **cli:** the World desk shows a country's page ([0ffadd0](https://github.com/nexow-ai/quantika/commit/0ffadd005c168d21d9e5319d94bdefbb9431c407))
* **data:** prediction markets' odds as symbols ([8c12f3c](https://github.com/nexow-ai/quantika/commit/8c12f3c46cf7017f50b02e206ada547fe84ba9f8))
* **run:** quantika-cli country, all that's known of a country on one page ([1c6efef](https://github.com/nexow-ai/quantika/commit/1c6efefc6598b79c1af72dd31c62412a88de016b))
* **world:** the odds of what's asked of a country, on the globe and in world ([621c645](https://github.com/nexow-ai/quantika/commit/621c6450b3594631b398c3a5142e19d057db85c1))

### Bug Fixes

* **data:** a war's deaths are in the country UCDP says ([19a3f9d](https://github.com/nexow-ai/quantika/commit/19a3f9d84ee307b6e5b1a05a1bf6209614473cff))
* show each frame whole, so pictures don't blink ([9fc5263](https://github.com/nexow-ai/quantika/commit/9fc5263b33938804d1bb7a1f86d9301050d8bfb9))

### Code Refactoring

* **data:** a country's trade and currency, and which economy sources failed ([307a378](https://github.com/nexow-ai/quantika/commit/307a378022c4d61d88cdf8a497e0c2cfb8e051eb))

### Documentation

* odds symbols and the odds layer ([cea8a5f](https://github.com/nexow-ai/quantika/commit/cea8a5fe34046348aa2b6d040db233655b28c8dd))
* the Country pane and quantika-cli country ([4e14bad](https://github.com/nexow-ai/quantika/commit/4e14bade69d96e84a209edd85d18b81ce7d26abc))
* the globe's intelligence brief ([c0f7c0f](https://github.com/nexow-ai/quantika/commit/c0f7c0f28eed362f90f58c431f00b560f91ca77f))

## [0.41.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.41.0-dev.2...v0.41.0-dev.3) (2026-12-25)

### Bug Fixes

* show each frame whole, so pictures don't blink ([9fc5263](https://github.com/nexow-ai/quantika/commit/9fc5263b33938804d1bb7a1f86d9301050d8bfb9))

## [0.41.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.41.0-dev.1...v0.41.0-dev.2) (2026-12-25)

### Features

* **cli:** a Country pane, opened from the globe with c ([14c5201](https://github.com/nexow-ai/quantika/commit/14c52019ea6aaa52fe30732d5bbcc8501b7789ee))
* **run:** quantika-cli country, all that's known of a country on one page ([1c6efef](https://github.com/nexow-ai/quantika/commit/1c6efefc6598b79c1af72dd31c62412a88de016b))

### Code Refactoring

* **data:** a country's trade and currency, and which economy sources failed ([307a378](https://github.com/nexow-ai/quantika/commit/307a378022c4d61d88cdf8a497e0c2cfb8e051eb))

### Documentation

* the Country pane and quantika-cli country ([4e14bad](https://github.com/nexow-ai/quantika/commit/4e14bade69d96e84a209edd85d18b81ce7d26abc))

## [0.41.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.40.0...v0.41.0-dev.1) (2026-12-25)

### Features

* **data:** prediction markets' odds as symbols ([8c12f3c](https://github.com/nexow-ai/quantika/commit/8c12f3c46cf7017f50b02e206ada547fe84ba9f8))
* **world:** the odds of what's asked of a country, on the globe and in world ([621c645](https://github.com/nexow-ai/quantika/commit/621c6450b3594631b398c3a5142e19d057db85c1))

### Documentation

* odds symbols and the odds layer ([cea8a5f](https://github.com/nexow-ai/quantika/commit/cea8a5fe34046348aa2b6d040db233655b28c8dd))

## [0.40.0](https://github.com/nexow-ai/quantika/compare/v0.39.0...v0.40.0) (2026-12-25)

### Features

* **cli:** a GLOBE pane with live layers ([debd511](https://github.com/nexow-ai/quantika/commit/debd5110d2c7d907704b1af77080864f61a0869a))
* **kwami:** draw the kwami library's own blob ([449bc2d](https://github.com/nexow-ai/quantika/commit/449bc2dd4c1e1431da30791afde4cc31da8be583))
* **kwami:** the blob beside or over a glass chat card ([0b4b32e](https://github.com/nexow-ai/quantika/commit/0b4b32e2af6b85b31cfea2468c61b2827596cdaf))

### Code Refactoring

* **cli:** a globe's camera selects a feature by its place ([a23bc3c](https://github.com/nexow-ai/quantika/commit/a23bc3c5269f7d3b23db862c9130ecbdbc5860bb))
* **data:** geo::market gives a country's stock market or currency ([ed87e1d](https://github.com/nexow-ai/quantika/commit/ed87e1d7f081b92935feb50cf7f347b9e5c6ea3d))

### Documentation

* the Globe pane in the README and the app's docs ([1378339](https://github.com/nexow-ai/quantika/commit/13783398ad661b0470cd2dc4a01a6a352de19873))

## [0.40.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.39.0...v0.40.0-dev.1) (2026-12-25)

### Features

* **cli:** a GLOBE pane with live layers ([debd511](https://github.com/nexow-ai/quantika/commit/debd5110d2c7d907704b1af77080864f61a0869a))
* **kwami:** draw the kwami library's own blob ([449bc2d](https://github.com/nexow-ai/quantika/commit/449bc2dd4c1e1431da30791afde4cc31da8be583))
* **kwami:** the blob beside or over a glass chat card ([0b4b32e](https://github.com/nexow-ai/quantika/commit/0b4b32e2af6b85b31cfea2468c61b2827596cdaf))

### Code Refactoring

* **cli:** a globe's camera selects a feature by its place ([a23bc3c](https://github.com/nexow-ai/quantika/commit/a23bc3c5269f7d3b23db862c9130ecbdbc5860bb))
* **data:** geo::market gives a country's stock market or currency ([ed87e1d](https://github.com/nexow-ai/quantika/commit/ed87e1d7f081b92935feb50cf7f347b9e5c6ea3d))

### Documentation

* the Globe pane in the README and the app's docs ([1378339](https://github.com/nexow-ai/quantika/commit/13783398ad661b0470cd2dc4a01a6a352de19873))

## [0.39.0](https://github.com/nexow-ai/quantika/compare/v0.38.0...v0.39.0) (2026-12-25)

### Features

* **claude:** Claude Code panes run their commands in the system's sandbox ([1c885de](https://github.com/nexow-ai/quantika/commit/1c885de76e52ee3018987a6755ee0b9e8e27867b))
* **data:** live feeds reach the network through an HTTPS proxy ([4d0ad94](https://github.com/nexow-ai/quantika/commit/4d0ad94614ebdd262478d27f7d0317f777260b28))

### Bug Fixes

* **control:** keys sent through the app's socket never reach a shell ([32a5bb6](https://github.com/nexow-ai/quantika/commit/32a5bb6cf1c6eb2acd37525ae556dd02d1d9ad41))

## [0.39.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.38.0...v0.39.0-dev.1) (2026-12-25)

### Features

* **claude:** Claude Code panes run their commands in the system's sandbox ([1c885de](https://github.com/nexow-ai/quantika/commit/1c885de76e52ee3018987a6755ee0b9e8e27867b))
* **data:** live feeds reach the network through an HTTPS proxy ([4d0ad94](https://github.com/nexow-ai/quantika/commit/4d0ad94614ebdd262478d27f7d0317f777260b28))

### Bug Fixes

* **control:** keys sent through the app's socket never reach a shell ([32a5bb6](https://github.com/nexow-ai/quantika/commit/32a5bb6cf1c6eb2acd37525ae556dd02d1d9ad41))

## [0.38.0](https://github.com/nexow-ai/quantika/compare/v0.37.0...v0.38.0) (2026-12-24)

### Features

* **claude:** Claude Code panes can't read the keys ([1c51871](https://github.com/nexow-ai/quantika/commit/1c5187101a80773a6e89a80986901cbce02de94f))
* **claude:** Opus 5.6 and Sonnet 5.6 in the model list ([493ce0b](https://github.com/nexow-ai/quantika/commit/493ce0b6bc5dc819964f263fa45857b5e6f0f278))
* **cli:** a folder never opened shows the Overview desk, a second tab the dashboard ([b3865c7](https://github.com/nexow-ai/quantika/commit/b3865c7d09e2b7e9ccce4bb997c32ef3072245d9))
* **cli:** Alt+L puts a pane on a link, and a symbol opened there shows in each pane on it ([e048957](https://github.com/nexow-ai/quantika/commit/e04895776342f170b8e65c20ec7ff4a0c7a3702b))
* **cli:** built-in panes show their last good answer offline ([1f705a6](https://github.com/nexow-ai/quantika/commit/1f705a6d81f5d2b25611d09a5c5ded0cbe9fb046))
* **cli:** copy, rename and archive projects, and a Projects pane ([25ca4ad](https://github.com/nexow-ai/quantika/commit/25ca4ad098be6e09fb78c2da0d2c6d60bcc26b5d))
* **cli:** dashboard templates and share files ([e2f130f](https://github.com/nexow-ai/quantika/commit/e2f130f0855a092f6315a1580bc4940f93100e63))
* **cli:** every pane opens with data ([f2a8f09](https://github.com/nexow-ai/quantika/commit/f2a8f0992b452d2f6769b8dfc632d46b1e983ef8))
* **cli:** frames carry their time, column formats and what a row opens ([d00e954](https://github.com/nexow-ai/quantika/commit/d00e954958273acd4d60e161d2ea16130533616f))
* **cli:** quantika-cli tool, built-in tools kept and shared ([3214faa](https://github.com/nexow-ai/quantika/commit/3214faacedc7813d0fb18c23d1bcd8ddd08f574c))
* **cli:** s and S sort a widget's tables ([d81d8b0](https://github.com/nexow-ai/quantika/commit/d81d8b0b303709e6b29d94ff492e63e4e3ecc0ca))
* **cli:** several dashboards in a project, and a gallery of desks ([d5b04b8](https://github.com/nexow-ai/quantika/commit/d5b04b80610b2c18e20587923e76f81d51e4a6db))
* **cli:** suggestions where a pane waits for the user ([a8f5df9](https://github.com/nexow-ai/quantika/commit/a8f5df98dbf70f32e5a357f003f1969b11f6f622))
* **cli:** tool panes, and the picker's sections a key apart ([f627b60](https://github.com/nexow-ai/quantika/commit/f627b60279d5456fc8eba6987c1a09705d46c004))
* **data:** copy a project's data, and count its runs without opening it to write ([9f0aece](https://github.com/nexow-ai/quantika/commit/9f0aece4c977834ad78f93a1a26c78486dcca757))
* **data:** wars, disasters, straits and travel warnings by place, with the markets each touches ([2356d23](https://github.com/nexow-ai/quantika/commit/2356d23076090f20a38c592aadf6ca734a425884))
* **run:** quantika-cli world ([08e5507](https://github.com/nexow-ai/quantika/commit/08e5507b3b59ba56727b816c6eb2dadb017db117))

### Bug Fixes

* **agents:** refuse line breaks in curl config values ([323d53f](https://github.com/nexow-ai/quantika/commit/323d53f2edd1270c581a38618b17a70f54e93379))
* **cli:** a session's empty pane reopens empty ([3c19a4f](https://github.com/nexow-ai/quantika/commit/3c19a4f6b3419aa73bff2148f2b7b640fc0b31ad))
* **cli:** three app bugs ([a08a4b5](https://github.com/nexow-ai/quantika/commit/a08a4b57f3b9dafc82fe37bd22545431a2aa419d))
* **control:** real money waits for a person even without QUANTIKA_SOCKET ([91a5f56](https://github.com/nexow-ai/quantika/commit/91a5f560ea98e322b0ddf3ce7c012048a0919074))
* **data:** feeds keep their last good copy and fail alone ([2b9394a](https://github.com/nexow-ai/quantika/commit/2b9394a3cd125f868023cea1cef9b94d9ef9a861))
* **data:** two threads keeping the same copy of a feed write apart ([327d9bd](https://github.com/nexow-ai/quantika/commit/327d9bd8373553c8a6b80149a9172d889817c6bd))
* **data:** websockets that go silent reconnect, and send without delay ([980dc77](https://github.com/nexow-ai/quantika/commit/980dc77411cb788677725e318086cd7b8533c859))
* **kwami:** untrusted text stays data, and untrusted projects' code doesn't run ([0097827](https://github.com/nexow-ai/quantika/commit/00978278be5a4dd07355b1b144bfe279966ba003))

### Chores

* **engine:** then_some for plain values, as clippy 1.101 asks ([9da3ca9](https://github.com/nexow-ai/quantika/commit/9da3ca9218007620e3d9d9cd6817a67dd14a94a8))

## [0.38.0-dev.12](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.11...v0.38.0-dev.12) (2026-12-24)

### Features

* **data:** wars, disasters, straits and travel warnings by place, with the markets each touches ([2356d23](https://github.com/nexow-ai/quantika/commit/2356d23076090f20a38c592aadf6ca734a425884))
* **run:** quantika-cli world ([08e5507](https://github.com/nexow-ai/quantika/commit/08e5507b3b59ba56727b816c6eb2dadb017db117))

### Bug Fixes

* **data:** two threads keeping the same copy of a feed write apart ([327d9bd](https://github.com/nexow-ai/quantika/commit/327d9bd8373553c8a6b80149a9172d889817c6bd))

## [0.38.0-dev.11](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.10...v0.38.0-dev.11) (2026-12-24)

### Features

* **cli:** copy, rename and archive projects, and a Projects pane ([25ca4ad](https://github.com/nexow-ai/quantika/commit/25ca4ad098be6e09fb78c2da0d2c6d60bcc26b5d))
* **data:** copy a project's data, and count its runs without opening it to write ([9f0aece](https://github.com/nexow-ai/quantika/commit/9f0aece4c977834ad78f93a1a26c78486dcca757))

## [0.38.0-dev.10](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.9...v0.38.0-dev.10) (2026-12-24)

### Features

* **cli:** dashboard templates and share files ([e2f130f](https://github.com/nexow-ai/quantika/commit/e2f130f0855a092f6315a1580bc4940f93100e63))

## [0.38.0-dev.9](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.8...v0.38.0-dev.9) (2026-12-24)

### Features

* **cli:** a folder never opened shows the Overview desk, a second tab the dashboard ([b3865c7](https://github.com/nexow-ai/quantika/commit/b3865c7d09e2b7e9ccce4bb997c32ef3072245d9))

### Bug Fixes

* **cli:** a session's empty pane reopens empty ([3c19a4f](https://github.com/nexow-ai/quantika/commit/3c19a4f6b3419aa73bff2148f2b7b640fc0b31ad))

## [0.38.0-dev.8](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.7...v0.38.0-dev.8) (2026-12-24)

### Features

* **cli:** several dashboards in a project, and a gallery of desks ([d5b04b8](https://github.com/nexow-ai/quantika/commit/d5b04b80610b2c18e20587923e76f81d51e4a6db))

## [0.38.0-dev.7](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.6...v0.38.0-dev.7) (2026-12-24)

### Features

* **cli:** built-in panes show their last good answer offline ([1f705a6](https://github.com/nexow-ai/quantika/commit/1f705a6d81f5d2b25611d09a5c5ded0cbe9fb046))

## [0.38.0-dev.6](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.5...v0.38.0-dev.6) (2026-12-24)

### Features

* **cli:** every pane opens with data ([f2a8f09](https://github.com/nexow-ai/quantika/commit/f2a8f0992b452d2f6769b8dfc632d46b1e983ef8))
* **cli:** suggestions where a pane waits for the user ([a8f5df9](https://github.com/nexow-ai/quantika/commit/a8f5df98dbf70f32e5a357f003f1969b11f6f622))

## [0.38.0-dev.5](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.4...v0.38.0-dev.5) (2026-12-24)

### Features

* **cli:** s and S sort a widget's tables ([d81d8b0](https://github.com/nexow-ai/quantika/commit/d81d8b0b303709e6b29d94ff492e63e4e3ecc0ca))
* **cli:** tool panes, and the picker's sections a key apart ([f627b60](https://github.com/nexow-ai/quantika/commit/f627b60279d5456fc8eba6987c1a09705d46c004))

## [0.38.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.3...v0.38.0-dev.4) (2026-12-24)

### Features

* **cli:** Alt+L puts a pane on a link, and a symbol opened there shows in each pane on it ([e048957](https://github.com/nexow-ai/quantika/commit/e04895776342f170b8e65c20ec7ff4a0c7a3702b))

## [0.38.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.2...v0.38.0-dev.3) (2026-12-24)

### Features

* **cli:** quantika-cli tool, built-in tools kept and shared ([3214faa](https://github.com/nexow-ai/quantika/commit/3214faacedc7813d0fb18c23d1bcd8ddd08f574c))

## [0.38.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.38.0-dev.1...v0.38.0-dev.2) (2026-12-24)

### Features

* **cli:** frames carry their time, column formats and what a row opens ([d00e954](https://github.com/nexow-ai/quantika/commit/d00e954958273acd4d60e161d2ea16130533616f))

## [0.38.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.37.1-dev.1...v0.38.0-dev.1) (2026-12-24)

### Features

* **claude:** Claude Code panes can't read the keys ([1c51871](https://github.com/nexow-ai/quantika/commit/1c5187101a80773a6e89a80986901cbce02de94f))
* **claude:** Opus 5.6 and Sonnet 5.6 in the model list ([493ce0b](https://github.com/nexow-ai/quantika/commit/493ce0b6bc5dc819964f263fa45857b5e6f0f278))

### Bug Fixes

* **agents:** refuse line breaks in curl config values ([323d53f](https://github.com/nexow-ai/quantika/commit/323d53f2edd1270c581a38618b17a70f54e93379))
* **cli:** three app bugs ([a08a4b5](https://github.com/nexow-ai/quantika/commit/a08a4b57f3b9dafc82fe37bd22545431a2aa419d))
* **data:** feeds keep their last good copy and fail alone ([2b9394a](https://github.com/nexow-ai/quantika/commit/2b9394a3cd125f868023cea1cef9b94d9ef9a861))
* **data:** websockets that go silent reconnect, and send without delay ([980dc77](https://github.com/nexow-ai/quantika/commit/980dc77411cb788677725e318086cd7b8533c859))
* **kwami:** untrusted text stays data, and untrusted projects' code doesn't run ([0097827](https://github.com/nexow-ai/quantika/commit/00978278be5a4dd07355b1b144bfe279966ba003))

### Chores

* **engine:** then_some for plain values, as clippy 1.101 asks ([9da3ca9](https://github.com/nexow-ai/quantika/commit/9da3ca9218007620e3d9d9cd6817a67dd14a94a8))

## [0.37.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.37.0...v0.37.1-dev.1) (2026-12-24)

### Bug Fixes

* **control:** real money waits for a person even without QUANTIKA_SOCKET ([91a5f56](https://github.com/nexow-ai/quantika/commit/91a5f560ea98e322b0ddf3ce7c012048a0919074))

## [0.37.0](https://github.com/nexow-ai/quantika/compare/v0.36.1...v0.37.0) (2026-12-24)

### Features

* **cli:** group the pane picker's cards by what they're for ([3a3f60e](https://github.com/nexow-ai/quantika/commit/3a3f60e794f440c18855e30ee203cb2c9540a348))

### Documentation

* **app:** say the pane picker is in sections ([433933c](https://github.com/nexow-ai/quantika/commit/433933cc57c4e96784ad8ca9c8e9c1f263475bd2))

## [0.37.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.36.1...v0.37.0-dev.1) (2026-12-24)

### Features

* **cli:** group the pane picker's cards by what they're for ([3a3f60e](https://github.com/nexow-ai/quantika/commit/3a3f60e794f440c18855e30ee203cb2c9540a348))

### Documentation

* **app:** say the pane picker is in sections ([433933c](https://github.com/nexow-ai/quantika/commit/433933cc57c4e96784ad8ca9c8e9c1f263475bd2))

## [0.36.1](https://github.com/nexow-ai/quantika/compare/v0.36.0...v0.36.1) (2026-12-24)

### Bug Fixes

* **cli:** keep the Signals pane's bars of today at today late in the day ([a21d034](https://github.com/nexow-ai/quantika/commit/a21d0346c185f374dc51b997c59e0a333f415721))
* **cli:** stop the pane picker's icons hiding its cards in the window ([7281774](https://github.com/nexow-ai/quantika/commit/7281774d6bd499a950ebe9971b4aa818c0a84827))

### Tests

* **cli:** make the calendar test independent of the time of day ([81a2b52](https://github.com/nexow-ai/quantika/commit/81a2b528b7487b80a94d7944a45ccac1623d2776))

### Styles

* **cli:** format the picture test ([482ee2d](https://github.com/nexow-ai/quantika/commit/482ee2dd67fa156ac4ab1c6eaa5b28999ab4ff7f))

## [0.36.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.36.0...v0.36.1-dev.1) (2026-12-24)

### Bug Fixes

* **cli:** keep the Signals pane's bars of today at today late in the day ([a21d034](https://github.com/nexow-ai/quantika/commit/a21d0346c185f374dc51b997c59e0a333f415721))
* **cli:** stop the pane picker's icons hiding its cards in the window ([7281774](https://github.com/nexow-ai/quantika/commit/7281774d6bd499a950ebe9971b4aa818c0a84827))

### Tests

* **cli:** make the calendar test independent of the time of day ([81a2b52](https://github.com/nexow-ai/quantika/commit/81a2b528b7487b80a94d7944a45ccac1623d2776))

### Styles

* **cli:** format the picture test ([482ee2d](https://github.com/nexow-ai/quantika/commit/482ee2dd67fa156ac4ab1c6eaa5b28999ab4ff7f))

## [0.36.0](https://github.com/nexow-ai/quantika/compare/v0.35.0...v0.36.0) (2026-12-23)

### Features

* **site:** show WhatsApp's QR link and a chat across the window ([db46392](https://github.com/nexow-ai/quantika/commit/db4639207a4ceffa6056061ed7cb170e351978ae))

### Bug Fixes

* **cli:** name agents the Other agent card offers ([1486886](https://github.com/nexow-ai/quantika/commit/14868863a8b24982d8506b0e17e27e9f539e6fbe))

### Chores

* merge main into dev ([be86fb8](https://github.com/nexow-ai/quantika/commit/be86fb8721dbe25658324abeeb5773a3a0b986d9))

## [0.36.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.35.0...v0.36.0-dev.1) (2026-12-23)

### Features

* **site:** show WhatsApp's QR link and a chat across the window ([db46392](https://github.com/nexow-ai/quantika/commit/db4639207a4ceffa6056061ed7cb170e351978ae))

### Bug Fixes

* **cli:** name agents the Other agent card offers ([1486886](https://github.com/nexow-ai/quantika/commit/14868863a8b24982d8506b0e17e27e9f539e6fbe))

### Chores

* merge main into dev ([be86fb8](https://github.com/nexow-ai/quantika/commit/be86fb8721dbe25658324abeeb5773a3a0b986d9))

## [0.35.0](https://github.com/nexow-ai/quantika/compare/v0.34.0...v0.35.0) (2026-12-23)

### Features

* **cli:** add a browser pane, signed in per project ([dbc956f](https://github.com/nexow-ai/quantika/commit/dbc956f59a7b1bb5b938adb3110a013f67a21408))
* **cli:** add Kwami, an AI that knows and works Quantika ([425958d](https://github.com/nexow-ai/quantika/commit/425958dd55d277a55fb609ae621b9c2e1f361b13))
* **cli:** hand jobs to coding agents with app tell and a first prompt ([a520fb2](https://github.com/nexow-ai/quantika/commit/a520fb2581ea14c2100def8f19dd3de2fda10441))
* **desktop:** report the mouse in pixels when the app asks ([b8a13d4](https://github.com/nexow-ai/quantika/commit/b8a13d4f552ab39eb7ac9bf49745aa3e54045e48))

### Bug Fixes

* **cli:** fit five cards a row and keep the tabs in sight above the grid ([4ae574a](https://github.com/nexow-ai/quantika/commit/4ae574aada2148795b9703f34a08f199bc46d037))
* **cli:** leave pictures out of the screen text agents read ([b495a88](https://github.com/nexow-ai/quantika/commit/b495a8855915a3560a0d245be4a10872b2e9b4c5))
* **cli:** redraw what a popup over a picture leaves behind ([45a0ccf](https://github.com/nexow-ai/quantika/commit/45a0ccf3e7cf05f824d492d356ed4696310b8a74))
* **cli:** stop an agent's answer at a real-money prompt it opens ([dc9269b](https://github.com/nexow-ai/quantika/commit/dc9269bcfd9b0c6df5641b16c4618e49c7225f11))

### Code Refactoring

* **agents:** share the Claude sign-in and the curl config quoting ([9cb6225](https://github.com/nexow-ai/quantika/commit/9cb62250611ff15e3824ceb81d4414c0567e3f87))
* **cli:** build quantika-cli's help in a function ([869e137](https://github.com/nexow-ai/quantika/commit/869e137492ed3a8a9eb3fb21078d57c44bdd00f0))
* **data:** let ws::connect take a request with headers ([bb48576](https://github.com/nexow-ai/quantika/commit/bb48576ee0708451820be63266d602a14a98ae7d))

### Documentation

* add Kwami to the README's pane table ([ceac0a8](https://github.com/nexow-ai/quantika/commit/ceac0a8b823066b7c34b7057e224061f89fc5bc6))
* add the browser pane to the README and the guides ([efd5f0f](https://github.com/nexow-ai/quantika/commit/efd5f0f755a1400d70eb97b5a9d958a6e5be497d))

### Chores

* merge dev into feat/pane-browser ([221b052](https://github.com/nexow-ai/quantika/commit/221b052738beebf98831dde5b730b754a941e405))
* merge dev into feat/pane-browser ([6bf12d8](https://github.com/nexow-ai/quantika/commit/6bf12d8c43b3282e78df88daa67e4452ac87be7c))
* merge dev into feat/pane-browser ([e7cba2a](https://github.com/nexow-ai/quantika/commit/e7cba2a1b5c001193667529fea3f66e73b5c9a3b))
* merge main into dev ([dc18404](https://github.com/nexow-ai/quantika/commit/dc18404186f2e886b3dd5080b324a6eaca65005f))

## [0.35.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.34.0...v0.35.0-dev.1) (2026-12-23)

### Features

* **cli:** add Kwami, an AI that knows and works Quantika ([425958d](https://github.com/nexow-ai/quantika/commit/425958dd55d277a55fb609ae621b9c2e1f361b13))
* **cli:** hand jobs to coding agents with app tell and a first prompt ([a520fb2](https://github.com/nexow-ai/quantika/commit/a520fb2581ea14c2100def8f19dd3de2fda10441))

### Bug Fixes

* **cli:** fit five cards a row and keep the tabs in sight above the grid ([4ae574a](https://github.com/nexow-ai/quantika/commit/4ae574aada2148795b9703f34a08f199bc46d037))
* **cli:** stop an agent's answer at a real-money prompt it opens ([dc9269b](https://github.com/nexow-ai/quantika/commit/dc9269bcfd9b0c6df5641b16c4618e49c7225f11))

### Code Refactoring

* **agents:** share the Claude sign-in and the curl config quoting ([9cb6225](https://github.com/nexow-ai/quantika/commit/9cb62250611ff15e3824ceb81d4414c0567e3f87))
* **cli:** build quantika-cli's help in a function ([869e137](https://github.com/nexow-ai/quantika/commit/869e137492ed3a8a9eb3fb21078d57c44bdd00f0))
* **data:** let ws::connect take a request with headers ([bb48576](https://github.com/nexow-ai/quantika/commit/bb48576ee0708451820be63266d602a14a98ae7d))

### Documentation

* add Kwami to the README's pane table ([ceac0a8](https://github.com/nexow-ai/quantika/commit/ceac0a8b823066b7c34b7057e224061f89fc5bc6))

### Chores

* merge main into dev ([dc18404](https://github.com/nexow-ai/quantika/commit/dc18404186f2e886b3dd5080b324a6eaca65005f))

## [0.34.0](https://github.com/nexow-ai/quantika/compare/v0.33.0...v0.34.0) (2026-12-23)

### Features

* **cli:** add kalipso's pane keys ([96fa7a0](https://github.com/nexow-ai/quantika/commit/96fa7a0737cf38791a0c1db4756ecea66f157c15))
* **cli:** pick a terminal, Claude Code or an agent by number in the grid ([c1be0a6](https://github.com/nexow-ai/quantika/commit/c1be0a6d172e27224dac9b182e4059dce9970327))
* **desktop:** add kalipso's window keys ([df780ab](https://github.com/nexow-ai/quantika/commit/df780abad3fb0f091a9f4d2cbab565dfae68b842))

### Chores

* merge dev into feat/kalipso-keys ([0f96528](https://github.com/nexow-ai/quantika/commit/0f96528c436dd6a0809bfebdacb49c65418d9b5b))
* merge main into dev ([bd24d3b](https://github.com/nexow-ai/quantika/commit/bd24d3b0c65817798c08e86dcf2296ca53cef139))

## [0.34.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.33.0...v0.34.0-dev.1) (2026-12-23)

### Features

* **cli:** add kalipso's pane keys ([96fa7a0](https://github.com/nexow-ai/quantika/commit/96fa7a0737cf38791a0c1db4756ecea66f157c15))
* **cli:** pick a terminal, Claude Code or an agent by number in the grid ([c1be0a6](https://github.com/nexow-ai/quantika/commit/c1be0a6d172e27224dac9b182e4059dce9970327))
* **desktop:** add kalipso's window keys ([df780ab](https://github.com/nexow-ai/quantika/commit/df780abad3fb0f091a9f4d2cbab565dfae68b842))

### Chores

* merge dev into feat/kalipso-keys ([0f96528](https://github.com/nexow-ai/quantika/commit/0f96528c436dd6a0809bfebdacb49c65418d9b5b))
* merge main into dev ([bd24d3b](https://github.com/nexow-ai/quantika/commit/bd24d3b0c65817798c08e86dcf2296ca53cef139))

## [0.33.0](https://github.com/nexow-ai/quantika/compare/v0.32.0...v0.33.0) (2026-12-23)

### Features

* **cli:** add a WhatsApp pane, linked by its QR code ([077dab9](https://github.com/nexow-ai/quantika/commit/077dab961b5c15456ee9a8a3f03ee1f10ffd9d14))
* **cli:** paste into the focused pane ([abe40d3](https://github.com/nexow-ai/quantika/commit/abe40d35577b7039b2c2a65993f7d6f8414356d5))
* **desktop:** paste the path of a file dropped on the window ([b22e626](https://github.com/nexow-ai/quantika/commit/b22e6262b0b3025c804f6d01c25a238d03c5e8cf))
* **site:** show new dashboards instead of repeated yield surfaces ([9d0bb12](https://github.com/nexow-ai/quantika/commit/9d0bb12bf8fa236a507346eb676b3fd0504f1dac))
* **site:** show the screenshots as the tour on phones ([917329b](https://github.com/nexow-ai/quantika/commit/917329b17be2688a959e33d11e6c9a4419e146bb))

### Bug Fixes

* **site:** stop the pages scrolling sideways on narrow screens ([a1204ec](https://github.com/nexow-ai/quantika/commit/a1204ec6bfa09ad880b5883949684db3b7fa726e))

### Code Refactoring

* **cli:** fit pictures and title notices apart from drawing them ([c5a6d56](https://github.com/nexow-ai/quantika/commit/c5a6d561788f608c95f78997db0226119bdf8306))

### Documentation

* add guides to the app and to writing widgets ([89d4607](https://github.com/nexow-ai/quantika/commit/89d46073c39d71680c601c6cdb1790da19bd7497))
* correct the README's theme count, tab keys and connectors ([a2f2f5b](https://github.com/nexow-ai/quantika/commit/a2f2f5bd2ed71d8f8a2e9ba95587fdd79164b325))
* **site:** list the app and widget guides ([93abda5](https://github.com/nexow-ai/quantika/commit/93abda53065f5da21412c12ba05de789a1cd6cee))

## [0.33.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.33.0-dev.1...v0.33.0-dev.2) (2026-12-23)

### Features

* **site:** show new dashboards instead of repeated yield surfaces ([9d0bb12](https://github.com/nexow-ai/quantika/commit/9d0bb12bf8fa236a507346eb676b3fd0504f1dac))
* **site:** show the screenshots as the tour on phones ([917329b](https://github.com/nexow-ai/quantika/commit/917329b17be2688a959e33d11e6c9a4419e146bb))

### Bug Fixes

* **site:** stop the pages scrolling sideways on narrow screens ([a1204ec](https://github.com/nexow-ai/quantika/commit/a1204ec6bfa09ad880b5883949684db3b7fa726e))

### Documentation

* add guides to the app and to writing widgets ([89d4607](https://github.com/nexow-ai/quantika/commit/89d46073c39d71680c601c6cdb1790da19bd7497))
* correct the README's theme count, tab keys and connectors ([a2f2f5b](https://github.com/nexow-ai/quantika/commit/a2f2f5bd2ed71d8f8a2e9ba95587fdd79164b325))
* **site:** list the app and widget guides ([93abda5](https://github.com/nexow-ai/quantika/commit/93abda53065f5da21412c12ba05de789a1cd6cee))

## [0.33.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.32.0...v0.33.0-dev.1) (2026-12-23)

### Features

* **cli:** add a WhatsApp pane, linked by its QR code ([077dab9](https://github.com/nexow-ai/quantika/commit/077dab961b5c15456ee9a8a3f03ee1f10ffd9d14))
* **cli:** paste into the focused pane ([abe40d3](https://github.com/nexow-ai/quantika/commit/abe40d35577b7039b2c2a65993f7d6f8414356d5))
* **desktop:** paste the path of a file dropped on the window ([b22e626](https://github.com/nexow-ai/quantika/commit/b22e6262b0b3025c804f6d01c25a238d03c5e8cf))

### Code Refactoring

* **cli:** fit pictures and title notices apart from drawing them ([c5a6d56](https://github.com/nexow-ai/quantika/commit/c5a6d561788f608c95f78997db0226119bdf8306))

## [0.32.0](https://github.com/nexow-ai/quantika/compare/v0.31.0...v0.32.0) (2026-12-23)

### Features

* **site:** add a light theme ([cc6a53a](https://github.com/nexow-ai/quantika/commit/cc6a53a4f56a2f60a5768a1d4aca7ffb12b3509f))
* **site:** show the globe widget and the S&P 500 beside euro area yields ([a885fc4](https://github.com/nexow-ai/quantika/commit/a885fc4392f0267b102694fb469594c4649a3a91))
* **site:** show the options project, and Rates & Macro in the grid ([306c7da](https://github.com/nexow-ai/quantika/commit/306c7da1e4fc2fc1fbea1d4801691de12d0c58fb))
* **site:** show the Rates & Macro project on one screen ([57a8683](https://github.com/nexow-ai/quantika/commit/57a8683ac1f987fb11eb53749dc54a3851854f56))

## [0.32.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.32.0-dev.1...v0.32.0-dev.2) (2026-12-23)

### Features

* **site:** show the options project, and Rates & Macro in the grid ([306c7da](https://github.com/nexow-ai/quantika/commit/306c7da1e4fc2fc1fbea1d4801691de12d0c58fb))
* **site:** show the Rates & Macro project on one screen ([57a8683](https://github.com/nexow-ai/quantika/commit/57a8683ac1f987fb11eb53749dc54a3851854f56))

## [0.32.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.31.0...v0.32.0-dev.1) (2026-12-23)

### Features

* **site:** add a light theme ([cc6a53a](https://github.com/nexow-ai/quantika/commit/cc6a53a4f56a2f60a5768a1d4aca7ffb12b3509f))
* **site:** show the globe widget and the S&P 500 beside euro area yields ([a885fc4](https://github.com/nexow-ai/quantika/commit/a885fc4392f0267b102694fb469594c4649a3a91))

## [0.31.0](https://github.com/nexow-ai/quantika/compare/v0.30.0...v0.31.0) (2026-12-23)

### Features

* **cli:** draw GeoJSON on a 3D globe in widgets ([76d5d36](https://github.com/nexow-ai/quantika/commit/76d5d363189212a77f9cd3b7371121f0db912731))
* **data:** fetch map tiles from EOX::Maps and keep them on disk ([9ac5c85](https://github.com/nexow-ai/quantika/commit/9ac5c8502c6dc8b8918a3d99f08acb4a62e7afbb))
* **site:** show the tape and the Rates & Macro example on the homepage ([c9ab6d9](https://github.com/nexow-ai/quantika/commit/c9ab6d94c07488dad73562a6a4d0dac9476d44ed))

### Code Refactoring

* **cli:** wake the app for a spin with a ticker of its own ([45ce8cb](https://github.com/nexow-ai/quantika/commit/45ce8cb7a7c2365088ea9823d4807e63d8469429))

### Documentation

* describe the globe widget in the README ([117847a](https://github.com/nexow-ai/quantika/commit/117847ac4057918927d570ad4273c08039a8cd6b))

## [0.31.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.31.0-dev.1...v0.31.0-dev.2) (2026-12-23)

### Features

* **cli:** draw GeoJSON on a 3D globe in widgets ([76d5d36](https://github.com/nexow-ai/quantika/commit/76d5d363189212a77f9cd3b7371121f0db912731))
* **data:** fetch map tiles from EOX::Maps and keep them on disk ([9ac5c85](https://github.com/nexow-ai/quantika/commit/9ac5c8502c6dc8b8918a3d99f08acb4a62e7afbb))

### Code Refactoring

* **cli:** wake the app for a spin with a ticker of its own ([45ce8cb](https://github.com/nexow-ai/quantika/commit/45ce8cb7a7c2365088ea9823d4807e63d8469429))

### Documentation

* describe the globe widget in the README ([117847a](https://github.com/nexow-ai/quantika/commit/117847ac4057918927d570ad4273c08039a8cd6b))

## [0.31.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.30.0...v0.31.0-dev.1) (2026-12-23)

### Features

* **site:** show the tape and the Rates & Macro example on the homepage ([c9ab6d9](https://github.com/nexow-ai/quantika/commit/c9ab6d94c07488dad73562a6a4d0dac9476d44ed))

## [0.30.0](https://github.com/nexow-ai/quantika/compare/v0.29.0...v0.30.0) (2026-12-23)

### Features

* **core:** hold quantities in 128 bits ([1eee780](https://github.com/nexow-ai/quantika/commit/1eee7803ed2606bd97b96d50cdebba566f185c81))
* **run:** fetch again the bars whose volume an older version cut ([37c7bc8](https://github.com/nexow-ai/quantika/commit/37c7bc8c6884b69e79a7063d250d121c5d576500))
* **site:** show the app in screenshots on the homepage ([8d4b905](https://github.com/nexow-ai/quantika/commit/8d4b90554a25fe1fdb1d41f3af12fcacbdb2c853))

### Bug Fixes

* **cli:** chart PEPE in the Meme Coins example ([43179d1](https://github.com/nexow-ai/quantika/commit/43179d1b56afa007047ef3cd52b248a716bc55dc))

### Performance Improvements

* **cli:** spin a surface at 8 frames a second ([62ad759](https://github.com/nexow-ai/quantika/commit/62ad759934d4674ce8e8d6c15436dc1ce08e8608))

### Documentation

* sizes in 128 bits, bars of 56 bytes and ticks of 72 ([63bf939](https://github.com/nexow-ai/quantika/commit/63bf939c80c29a514919ecc7c1fff565908e6284))

## [0.30.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.30.0-dev.1...v0.30.0-dev.2) (2026-12-23)

### Features

* **site:** show the app in screenshots on the homepage ([8d4b905](https://github.com/nexow-ai/quantika/commit/8d4b90554a25fe1fdb1d41f3af12fcacbdb2c853))

## [0.30.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.29.1-dev.1...v0.30.0-dev.1) (2026-12-23)

### Features

* **core:** hold quantities in 128 bits ([1eee780](https://github.com/nexow-ai/quantika/commit/1eee7803ed2606bd97b96d50cdebba566f185c81))
* **run:** fetch again the bars whose volume an older version cut ([37c7bc8](https://github.com/nexow-ai/quantika/commit/37c7bc8c6884b69e79a7063d250d121c5d576500))

### Bug Fixes

* **cli:** chart PEPE in the Meme Coins example ([43179d1](https://github.com/nexow-ai/quantika/commit/43179d1b56afa007047ef3cd52b248a716bc55dc))

### Documentation

* sizes in 128 bits, bars of 56 bytes and ticks of 72 ([63bf939](https://github.com/nexow-ai/quantika/commit/63bf939c80c29a514919ecc7c1fff565908e6284))

## [0.29.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.29.0...v0.29.1-dev.1) (2026-12-23)

### Performance Improvements

* **cli:** spin a surface at 8 frames a second ([62ad759](https://github.com/nexow-ai/quantika/commit/62ad759934d4674ce8e8d6c15436dc1ce08e8608))

## [0.29.0](https://github.com/nexow-ai/quantika/compare/v0.28.0...v0.29.0) (2026-12-23)

### Features

* **cli:** add economy, curves, news, calendar, quote and search commands ([94662f9](https://github.com/nexow-ai/quantika/commit/94662f91be3c9d796f052eb3873dd4581502fa86))
* **cli:** add the Calendar pane, this week's economic releases ([dadc3c9](https://github.com/nexow-ai/quantika/commit/dadc3c902a01afab3e119bc9816251666b18ae87))
* **cli:** add the Economy pane, every country's figures and yield curves ([d9137b0](https://github.com/nexow-ai/quantika/commit/d9137b02e6cc6974f20ce3bfd073865e1de7e62f))
* **cli:** add the Markets pane, the library as a list, a heat map and a map ([fe3a578](https://github.com/nexow-ai/quantika/commit/fe3a578e8473218c560e26483d6e41d1441b9db1))
* **cli:** add the News pane, headlines by country, symbol or search ([3cc7483](https://github.com/nexow-ai/quantika/commit/3cc748315fd505146ef04058ec1082a6f7c28c07))
* **cli:** add the Options pane, a chain with its greeks and smile ([e545fd8](https://github.com/nexow-ai/quantika/commit/e545fd87f0a452aa6606692f3055facfa4fad12c))
* **cli:** add the Signals pane, what markets did lately from their daily bars ([5527103](https://github.com/nexow-ai/quantika/commit/552710373910eb75c135b93fbbcfd0060157ead9))
* **cli:** add the Surface pane, volatility and yields in 3D ([97ec8e2](https://github.com/nexow-ai/quantika/commit/97ec8e2eb18fefe8a7b5b04f74678cdea66ecda1))
* **cli:** correlate a library group as well as the watchlist ([9dcbfe9](https://github.com/nexow-ai/quantika/commit/9dcbfe92be825d1e5b4c993bfd6199c3729733f9))
* **cli:** fetch a library category or region, four at a time ([8a4d0c6](https://github.com/nexow-ai/quantika/commit/8a4d0c6e90d5e25efac4e262fd572ae1845e5119))
* **cli:** let a widget draw a surface in 3D ([b0d4365](https://github.com/nexow-ai/quantika/commit/b0d4365b2890b06dd18632cd2ae6c9dc98385248))
* **cli:** open a group's signals from the Markets pane with s ([3a351c5](https://github.com/nexow-ai/quantika/commit/3a351c582791a0e94cc81621891e31a4e6017f9b))
* **cli:** open a project started from the welcome on the markets, a chart and the news ([50d142d](https://github.com/nexow-ai/quantika/commit/50d142d86fb84d37a6b5286fff70ef31f62a7456))
* **cli:** seven example projects full of data, made once in the projects folder ([7752a8a](https://github.com/nexow-ai/quantika/commit/7752a8a13386a2ff221c05a0c9f3d42542749ccc))
* **cli:** show a sweep's map as a surface in 3D ([c8a5c79](https://github.com/nexow-ai/quantika/commit/c8a5c79711405f484f685e2c5c5e421b065c5bdc))
* **data:** add bond yields, US options and economies to the library ([30b6e9d](https://github.com/nexow-ai/quantika/commit/30b6e9da087cca85025d61e05817ff5846a14032))
* **data:** get quotes, options chains and searches from Yahoo ([e7996e5](https://github.com/nexow-ai/quantika/commit/e7996e59d51acc05bde65cd9ff6a7a3f8ba5c079))
* **data:** keep a news search to the last week unless it names a span ([2a1997c](https://github.com/nexow-ai/quantika/commit/2a1997c819b060423b3bd71343bdc79d04d17d7a))
* **data:** read yield curves, economies, headlines and the calendar ([07364ed](https://github.com/nexow-ai/quantika/commit/07364ed9193d7949609c3d0e6f32c92b0674a6d8))
* **data:** value options and their greeks by Black-Scholes ([1937a18](https://github.com/nexow-ai/quantika/commit/1937a18c9f7aa413793af6166092c8da69e91e30))
* **engine:** add RSI, z-score and ATR indicators ([3649f54](https://github.com/nexow-ai/quantika/commit/3649f5462e7b9efae87cc429af65924ca148720e))
* **site:** every market in the capabilities and three new tour chapters ([2e0b7de](https://github.com/nexow-ai/quantika/commit/2e0b7deb199f5b0c7beae61909a11ffc2c73154b))

### Bug Fixes

* **cli:** chart an economy's figures weekly and as a line ([cc679ec](https://github.com/nexow-ai/quantika/commit/cc679ec65fb26df6579cc97768e5c6fbda5171ad))
* **cli:** send a flag's second cell again once the flag is gone ([c5f765d](https://github.com/nexow-ai/quantika/commit/c5f765dc98d5e753cda3fcc0ee50161f31928419))
* **cli:** show what a source's thread runs into in the footer ([8e0ab1f](https://github.com/nexow-ai/quantika/commit/8e0ab1fca105b86fe7d210d4f6e6f2f406d4ba81))
* **cli:** space a line chart's labels by the widest of them ([fb70959](https://github.com/nexow-ai/quantika/commit/fb709593195e41616204d1589273556b6fc38482))
* **data:** give Binance an icon of its own ([e1409d7](https://github.com/nexow-ai/quantika/commit/e1409d765a4c3ab85a558cf4b15200bc7fc9bd5e))
* **data:** imply Yahoo's options' volatility from their last trades out of hours ([3ee8987](https://github.com/nexow-ai/quantika/commit/3ee8987de36b11087b8f1b7759734e091e0382be))
* **site:** name the tour's rates group as the app does ([6d688e4](https://github.com/nexow-ai/quantika/commit/6d688e480fbfcb739c538ca9807fd7d9448d43fc))

### Documentation

* **cli:** tell a project's agents of the data commands and new panes ([866b410](https://github.com/nexow-ai/quantika/commit/866b41013d3396a522bb5115441112bbcf81f6c7))
* **strategies:** the engine's indicators a strategy can use ([17d868a](https://github.com/nexow-ai/quantika/commit/17d868ad243e546bb45ab9cba9913a87074301c2))
* the market library, its new venues, panes and commands ([8856662](https://github.com/nexow-ai/quantika/commit/885666291e535034774665a148bb6828d12ef0f6))

### Tests

* **cli:** check that no market icon is a pane's ([914978b](https://github.com/nexow-ai/quantika/commit/914978b20386975c03d03c2391baf106c82642aa))

### Chores

* merge main into dev ([f8e71d4](https://github.com/nexow-ai/quantika/commit/f8e71d439792bec80841c94084d540c0717ae6e9))

## [0.29.0-dev.9](https://github.com/nexow-ai/quantika/compare/v0.29.0-dev.8...v0.29.0-dev.9) (2026-12-23)

### Features

* **site:** every market in the capabilities and three new tour chapters ([2e0b7de](https://github.com/nexow-ai/quantika/commit/2e0b7deb199f5b0c7beae61909a11ffc2c73154b))

### Bug Fixes

* **site:** name the tour's rates group as the app does ([6d688e4](https://github.com/nexow-ai/quantika/commit/6d688e480fbfcb739c538ca9807fd7d9448d43fc))

### Documentation

* **cli:** tell a project's agents of the data commands and new panes ([866b410](https://github.com/nexow-ai/quantika/commit/866b41013d3396a522bb5115441112bbcf81f6c7))
* **strategies:** the engine's indicators a strategy can use ([17d868a](https://github.com/nexow-ai/quantika/commit/17d868ad243e546bb45ab9cba9913a87074301c2))
* the market library, its new venues, panes and commands ([8856662](https://github.com/nexow-ai/quantika/commit/885666291e535034774665a148bb6828d12ef0f6))

## [0.29.0-dev.8](https://github.com/nexow-ai/quantika/compare/v0.29.0-dev.7...v0.29.0-dev.8) (2026-12-23)

### Features

* **cli:** open a project started from the welcome on the markets, a chart and the news ([50d142d](https://github.com/nexow-ai/quantika/commit/50d142d86fb84d37a6b5286fff70ef31f62a7456))
* **cli:** seven example projects full of data, made once in the projects folder ([7752a8a](https://github.com/nexow-ai/quantika/commit/7752a8a13386a2ff221c05a0c9f3d42542749ccc))

## [0.29.0-dev.7](https://github.com/nexow-ai/quantika/compare/v0.29.0-dev.6...v0.29.0-dev.7) (2026-12-23)

### Features

* **cli:** add the Signals pane, what markets did lately from their daily bars ([5527103](https://github.com/nexow-ai/quantika/commit/552710373910eb75c135b93fbbcfd0060157ead9))
* **cli:** open a group's signals from the Markets pane with s ([3a351c5](https://github.com/nexow-ai/quantika/commit/3a351c582791a0e94cc81621891e31a4e6017f9b))
* **engine:** add RSI, z-score and ATR indicators ([3649f54](https://github.com/nexow-ai/quantika/commit/3649f5462e7b9efae87cc429af65924ca148720e))

## [0.29.0-dev.6](https://github.com/nexow-ai/quantika/compare/v0.29.0-dev.5...v0.29.0-dev.6) (2026-12-23)

### Features

* **cli:** add the Calendar pane, this week's economic releases ([dadc3c9](https://github.com/nexow-ai/quantika/commit/dadc3c902a01afab3e119bc9816251666b18ae87))
* **cli:** add the Economy pane, every country's figures and yield curves ([d9137b0](https://github.com/nexow-ai/quantika/commit/d9137b02e6cc6974f20ce3bfd073865e1de7e62f))
* **cli:** add the News pane, headlines by country, symbol or search ([3cc7483](https://github.com/nexow-ai/quantika/commit/3cc748315fd505146ef04058ec1082a6f7c28c07))
* **data:** keep a news search to the last week unless it names a span ([2a1997c](https://github.com/nexow-ai/quantika/commit/2a1997c819b060423b3bd71343bdc79d04d17d7a))

### Bug Fixes

* **cli:** chart an economy's figures weekly and as a line ([cc679ec](https://github.com/nexow-ai/quantika/commit/cc679ec65fb26df6579cc97768e5c6fbda5171ad))

## [0.29.0-dev.5](https://github.com/nexow-ai/quantika/compare/v0.29.0-dev.4...v0.29.0-dev.5) (2026-12-23)

### Features

* **cli:** add the Options pane, a chain with its greeks and smile ([e545fd8](https://github.com/nexow-ai/quantika/commit/e545fd87f0a452aa6606692f3055facfa4fad12c))
* **data:** value options and their greeks by Black-Scholes ([1937a18](https://github.com/nexow-ai/quantika/commit/1937a18c9f7aa413793af6166092c8da69e91e30))

### Bug Fixes

* **cli:** space a line chart's labels by the widest of them ([fb70959](https://github.com/nexow-ai/quantika/commit/fb709593195e41616204d1589273556b6fc38482))
* **data:** imply Yahoo's options' volatility from their last trades out of hours ([3ee8987](https://github.com/nexow-ai/quantika/commit/3ee8987de36b11087b8f1b7759734e091e0382be))

## [0.29.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.29.0-dev.3...v0.29.0-dev.4) (2026-12-23)

### Features

* **cli:** add the Surface pane, volatility and yields in 3D ([97ec8e2](https://github.com/nexow-ai/quantika/commit/97ec8e2eb18fefe8a7b5b04f74678cdea66ecda1))
* **cli:** let a widget draw a surface in 3D ([b0d4365](https://github.com/nexow-ai/quantika/commit/b0d4365b2890b06dd18632cd2ae6c9dc98385248))
* **cli:** show a sweep's map as a surface in 3D ([c8a5c79](https://github.com/nexow-ai/quantika/commit/c8a5c79711405f484f685e2c5c5e421b065c5bdc))

## [0.29.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.29.0-dev.2...v0.29.0-dev.3) (2026-12-23)

### Features

* **cli:** add the Markets pane, the library as a list, a heat map and a map ([fe3a578](https://github.com/nexow-ai/quantika/commit/fe3a578e8473218c560e26483d6e41d1441b9db1))
* **cli:** correlate a library group as well as the watchlist ([9dcbfe9](https://github.com/nexow-ai/quantika/commit/9dcbfe92be825d1e5b4c993bfd6199c3729733f9))

### Bug Fixes

* **cli:** send a flag's second cell again once the flag is gone ([c5f765d](https://github.com/nexow-ai/quantika/commit/c5f765dc98d5e753cda3fcc0ee50161f31928419))
* **cli:** show what a source's thread runs into in the footer ([8e0ab1f](https://github.com/nexow-ai/quantika/commit/8e0ab1fca105b86fe7d210d4f6e6f2f406d4ba81))

## [0.29.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.29.0-dev.1...v0.29.0-dev.2) (2026-12-23)

### Bug Fixes

* **data:** give Binance an icon of its own ([e1409d7](https://github.com/nexow-ai/quantika/commit/e1409d765a4c3ab85a558cf4b15200bc7fc9bd5e))

### Tests

* **cli:** check that no market icon is a pane's ([914978b](https://github.com/nexow-ai/quantika/commit/914978b20386975c03d03c2391baf106c82642aa))

## [0.29.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.28.0...v0.29.0-dev.1) (2026-12-23)

### Features

* **cli:** add economy, curves, news, calendar, quote and search commands ([94662f9](https://github.com/nexow-ai/quantika/commit/94662f91be3c9d796f052eb3873dd4581502fa86))
* **cli:** fetch a library category or region, four at a time ([8a4d0c6](https://github.com/nexow-ai/quantika/commit/8a4d0c6e90d5e25efac4e262fd572ae1845e5119))
* **data:** add bond yields, US options and economies to the library ([30b6e9d](https://github.com/nexow-ai/quantika/commit/30b6e9da087cca85025d61e05817ff5846a14032))
* **data:** get quotes, options chains and searches from Yahoo ([e7996e5](https://github.com/nexow-ai/quantika/commit/e7996e59d51acc05bde65cd9ff6a7a3f8ba5c079))
* **data:** read yield curves, economies, headlines and the calendar ([07364ed](https://github.com/nexow-ai/quantika/commit/07364ed9193d7949609c3d0e6f32c92b0674a6d8))

### Chores

* merge main into dev ([f8e71d4](https://github.com/nexow-ai/quantika/commit/f8e71d439792bec80841c94084d540c0717ae6e9))

## [0.28.0](https://github.com/nexow-ai/quantika/compare/v0.27.1...v0.28.0) (2026-12-23)

### Features

* **cli:** list the library's markets and check they still trade ([b89f3f5](https://github.com/nexow-ai/quantika/commit/b89f3f5f2d68cdce6cff8a8d3cb6d30f1a001714))
* **cli:** list what a venue trades and the options on it ([6183db8](https://github.com/nexow-ai/quantika/commit/6183db852ee28cac2de9aed8f66a7f3531f079d6))
* **cli:** show countries' flags in the watchlist ([1a189f1](https://github.com/nexow-ai/quantika/commit/1a189f122e6cdf301527b75820b69ba404482990))
* **data:** add a library of 6,700 markets by category and region ([706c585](https://github.com/nexow-ai/quantika/commit/706c585ebd2dab6b7895d8251039009a4e7f5546))
* **data:** add Deribit's markets and crypto options to the library ([a1eb029](https://github.com/nexow-ai/quantika/commit/a1eb029d1d4807723a496786ad77e1898877352d))
* **data:** get every price of Binance and Hyperliquid in one request ([a21be9e](https://github.com/nexow-ai/quantika/commit/a21be9eabec5d97393587b558eeaed73f381a64a))
* **data:** get prices from Deribit, Binance's options and DEX pools ([a9511b4](https://github.com/nexow-ai/quantika/commit/a9511b4276de04b7bfa5d4f78bc0e1616c66db84))
* **data:** give tickers their funding, open interest and dollars traded ([1cc6b82](https://github.com/nexow-ai/quantika/commit/1cc6b8220122d1f266ea6f4d9365b5117e43dbce))

### Bug Fixes

* **cli:** end quietly when nobody reads a long list on ([d402981](https://github.com/nexow-ai/quantika/commit/d402981d010cad15f37eed16216f5c2fc5fa51f8))
* **data:** ask Yahoo for symbols with an ampersand ([9d6f131](https://github.com/nexow-ai/quantika/commit/9d6f131d7393e3797eac1d71af79239b1678609f))
* **data:** give stocks and ETFs icons of their own ([4427588](https://github.com/nexow-ai/quantika/commit/4427588c118b42ec63bd07542834af9aa02b4883))
* **desktop:** draw flags ([f073cb2](https://github.com/nexow-ai/quantika/commit/f073cb247f69f30e5c301a5dd0fa76072d49f8e8))

### Code Refactoring

* **core:** move resampling and short counts out of the panes ([def639a](https://github.com/nexow-ai/quantika/commit/def639a2261f6827ac3a98e0a489d2217fb7228d))

## [0.28.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.28.0-dev.2...v0.28.0-dev.3) (2026-12-23)

### Bug Fixes

* **data:** give stocks and ETFs icons of their own ([4427588](https://github.com/nexow-ai/quantika/commit/4427588c118b42ec63bd07542834af9aa02b4883))

## [0.28.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.28.0-dev.1...v0.28.0-dev.2) (2026-12-22)

### Features

* **cli:** list what a venue trades and the options on it ([6183db8](https://github.com/nexow-ai/quantika/commit/6183db852ee28cac2de9aed8f66a7f3531f079d6))
* **data:** add Deribit's markets and crypto options to the library ([a1eb029](https://github.com/nexow-ai/quantika/commit/a1eb029d1d4807723a496786ad77e1898877352d))
* **data:** get prices from Deribit, Binance's options and DEX pools ([a9511b4](https://github.com/nexow-ai/quantika/commit/a9511b4276de04b7bfa5d4f78bc0e1616c66db84))
* **data:** give tickers their funding, open interest and dollars traded ([1cc6b82](https://github.com/nexow-ai/quantika/commit/1cc6b8220122d1f266ea6f4d9365b5117e43dbce))

### Bug Fixes

* **cli:** end quietly when nobody reads a long list on ([d402981](https://github.com/nexow-ai/quantika/commit/d402981d010cad15f37eed16216f5c2fc5fa51f8))

### Code Refactoring

* **core:** move resampling and short counts out of the panes ([def639a](https://github.com/nexow-ai/quantika/commit/def639a2261f6827ac3a98e0a489d2217fb7228d))

## [0.28.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.27.1...v0.28.0-dev.1) (2026-12-22)

### Features

* **cli:** list the library's markets and check they still trade ([b89f3f5](https://github.com/nexow-ai/quantika/commit/b89f3f5f2d68cdce6cff8a8d3cb6d30f1a001714))
* **cli:** show countries' flags in the watchlist ([1a189f1](https://github.com/nexow-ai/quantika/commit/1a189f122e6cdf301527b75820b69ba404482990))
* **data:** add a library of 6,700 markets by category and region ([706c585](https://github.com/nexow-ai/quantika/commit/706c585ebd2dab6b7895d8251039009a4e7f5546))
* **data:** get every price of Binance and Hyperliquid in one request ([a21be9e](https://github.com/nexow-ai/quantika/commit/a21be9eabec5d97393587b558eeaed73f381a64a))

### Bug Fixes

* **data:** ask Yahoo for symbols with an ampersand ([9d6f131](https://github.com/nexow-ai/quantika/commit/9d6f131d7393e3797eac1d71af79239b1678609f))
* **desktop:** draw flags ([f073cb2](https://github.com/nexow-ai/quantika/commit/f073cb247f69f30e5c301a5dd0fa76072d49f8e8))

## [0.27.1](https://github.com/nexow-ai/quantika/compare/v0.27.0...v0.27.1) (2026-12-22)

### Build System

* **deps:** override svgo's css-what, css-select and domutils in the site ([bde9e24](https://github.com/nexow-ai/quantika/commit/bde9e244fe6a23d9a24acca9b8e9ab0b10d49b83))

## [0.27.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.27.0...v0.27.1-dev.1) (2026-12-22)

### Build System

* **deps:** override svgo's css-what, css-select and domutils in the site ([bde9e24](https://github.com/nexow-ai/quantika/commit/bde9e244fe6a23d9a24acca9b8e9ab0b10d49b83))

## [0.27.0](https://github.com/nexow-ai/quantika/compare/v0.26.0...v0.27.0) (2026-12-22)

### Features

* **cli:** the watchlist titles each group with its icon ([18e7755](https://github.com/nexow-ai/quantika/commit/18e77554a414145b3deb93430e591287d1a7544b))
* **data:** 85 default markets in groups, merged into existing watchlists once ([e591158](https://github.com/nexow-ai/quantika/commit/e5911585003311bcaace4bf3878579de824430fa))
* **desktop:** the intro sounds like a ship's computer waking ([53342cf](https://github.com/nexow-ai/quantika/commit/53342cf1516903427a0bd6449e0f0a45cf9e4058))
* **site:** the intro plays the app's new sound ([2c15215](https://github.com/nexow-ai/quantika/commit/2c15215f47efbe6a58da9357890fd1812d81c51b))
* **site:** the tour's watchlist in the app's groups, with their icons ([871d608](https://github.com/nexow-ai/quantika/commit/871d6081feb0ac32d6a1929d25a8be14c1649396))

### Documentation

* **data:** the watchlist's default markets and their groups ([f169718](https://github.com/nexow-ai/quantika/commit/f169718afd919ea895163c1cac32de3430049c9e))

## [0.27.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.26.0...v0.27.0-dev.1) (2026-12-22)

### Features

* **cli:** the watchlist titles each group with its icon ([18e7755](https://github.com/nexow-ai/quantika/commit/18e77554a414145b3deb93430e591287d1a7544b))
* **data:** 85 default markets in groups, merged into existing watchlists once ([e591158](https://github.com/nexow-ai/quantika/commit/e5911585003311bcaace4bf3878579de824430fa))
* **desktop:** the intro sounds like a ship's computer waking ([53342cf](https://github.com/nexow-ai/quantika/commit/53342cf1516903427a0bd6449e0f0a45cf9e4058))
* **site:** the intro plays the app's new sound ([2c15215](https://github.com/nexow-ai/quantika/commit/2c15215f47efbe6a58da9357890fd1812d81c51b))
* **site:** the tour's watchlist in the app's groups, with their icons ([871d608](https://github.com/nexow-ai/quantika/commit/871d6081feb0ac32d6a1929d25a8be14c1649396))

### Documentation

* **data:** the watchlist's default markets and their groups ([f169718](https://github.com/nexow-ai/quantika/commit/f169718afd919ea895163c1cac32de3430049c9e))

## [0.26.0](https://github.com/nexow-ai/quantika/compare/v0.25.0...v0.26.0) (2026-12-22)

### Features

* **site:** the intro's sound on the first click ([e7c20ac](https://github.com/nexow-ai/quantika/commit/e7c20acb8c57bb94225a17402b1d7ad210d25a26))

## [0.26.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.25.0...v0.26.0-dev.1) (2026-12-22)

### Features

* **site:** the intro's sound on the first click ([e7c20ac](https://github.com/nexow-ai/quantika/commit/e7c20acb8c57bb94225a17402b1d7ad210d25a26))

## [0.25.0](https://github.com/nexow-ai/quantika/compare/v0.24.0...v0.25.0) (2026-12-22)

### Features

* **site:** the app's opening intro on the home page ([64bc4ab](https://github.com/nexow-ai/quantika/commit/64bc4abecd224e98130b4fdb6e05c33f144b1b53))

### Chores

* **assets:** the glow light, icon and terminal wallpapers ([b541e83](https://github.com/nexow-ai/quantika/commit/b541e83a34a8586dcdf5fd760e78be5c7d482d42))

## [0.25.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.24.0...v0.25.0-dev.1) (2026-12-22)

### Features

* **site:** the app's opening intro on the home page ([64bc4ab](https://github.com/nexow-ai/quantika/commit/64bc4abecd224e98130b4fdb6e05c33f144b1b53))

### Chores

* **assets:** the glow light, icon and terminal wallpapers ([b541e83](https://github.com/nexow-ai/quantika/commit/b541e83a34a8586dcdf5fd760e78be5c7d482d42))

## [0.24.0](https://github.com/nexow-ai/quantika/compare/v0.23.0...v0.24.0) (2026-12-22)

### Features

* **cli:** a futuristic launchpad as the welcome ([f1c0b28](https://github.com/nexow-ai/quantika/commit/f1c0b28d5db3e772274e9bc1d84c01abb91edb4f))
* **cli:** glass and glow themes, and backgrounds in a tabbed Theme popover ([ddd8d09](https://github.com/nexow-ai/quantika/commit/ddd8d09327217f6c227a4f9c159acd9635c8a212))
* **desktop:** an opening intro with a synthesized sound ([4404c82](https://github.com/nexow-ai/quantika/commit/4404c8290fcaea61c8c290dc8884d1852574d7ba))
* **desktop:** wallpapers and frosted glass behind the text ([de5136a](https://github.com/nexow-ai/quantika/commit/de5136a90b144c8d0df0eaa28ebb671c47f82a15))

## [0.24.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.23.0...v0.24.0-dev.1) (2026-12-22)

### Features

* **cli:** a futuristic launchpad as the welcome ([f1c0b28](https://github.com/nexow-ai/quantika/commit/f1c0b28d5db3e772274e9bc1d84c01abb91edb4f))
* **cli:** glass and glow themes, and backgrounds in a tabbed Theme popover ([ddd8d09](https://github.com/nexow-ai/quantika/commit/ddd8d09327217f6c227a4f9c159acd9635c8a212))
* **desktop:** an opening intro with a synthesized sound ([4404c82](https://github.com/nexow-ai/quantika/commit/4404c8290fcaea61c8c290dc8884d1852574d7ba))
* **desktop:** wallpapers and frosted glass behind the text ([de5136a](https://github.com/nexow-ai/quantika/commit/de5136a90b144c8d0df0eaa28ebb671c47f82a15))

## [0.23.0](https://github.com/nexow-ai/quantika/compare/v0.22.0...v0.23.0) (2026-12-22)

### Features

* **cli:** a Portfolio pane, and quantika-cli portfolio ([b270e97](https://github.com/nexow-ai/quantika/commit/b270e97874790d9556ca9e2524014dfdb0047c42))
* **cli:** a Widget pane that shows a project's program live ([ba4f545](https://github.com/nexow-ai/quantika/commit/ba4f5454f5af40a9c8c6accf846e37fa4f6559bf))
* **cli:** agents in a terminal pane drive the app with quantika-cli app ([a049bea](https://github.com/nexow-ai/quantika/commit/a049bea75f47746126d7fbf269c7e60f5d89fdfe))
* **cli:** an Alerts pane that tells when a price gets there ([f061d5a](https://github.com/nexow-ai/quantika/commit/f061d5a6e8503bc752dcb4c24bc4dad1966bd850))
* **cli:** bots, the live runs a project keeps by name ([d48b0db](https://github.com/nexow-ai/quantika/commit/d48b0dbed2667709e7a8cd55d0e70843f09fc172))
* **cli:** keep venue keys outside projects, which name them ([4aa1ea1](https://github.com/nexow-ai/quantika/commit/4aa1ea135cca055cf92b25106ae087ea783cfc1e))
* **cli:** move panes with Alt+M, or by dropping a title on another ([03884f6](https://github.com/nexow-ai/quantika/commit/03884f6e92bfbf3cb4dc18edb823740081989b86))
* **cli:** open each project on its own data, its layout inside it ([f31cb85](https://github.com/nexow-ai/quantika/commit/f31cb85b5895f7c71853f366fba55a98f9d915df))
* **cli:** print the stored series and any symbol's bars for programs ([4376afb](https://github.com/nexow-ai/quantika/commit/4376afb818cf9ae4d69e98ac099c9000343cde70))
* **cli:** show how the watchlist moves together ([3f520ac](https://github.com/nexow-ai/quantika/commit/3f520ac8370d9bb27b40438c009ed10fdd2d24d8))
* **cli:** swap two panes and turn a split in the layout tree ([03f2263](https://github.com/nexow-ai/quantika/commit/03f22632a5bd43f48731ea309f9d88e0ab9a5246))
* **cli:** widgets, programs of a project's that print charts as JSON ([4c86500](https://github.com/nexow-ai/quantika/commit/4c865001d19f9569146de6ba3dafe377c3285939))
* **data:** keep price alerts in the catalog, at schema version 2 ([3ae14c2](https://github.com/nexow-ai/quantika/commit/3ae14c2c86863174ecf2da54b3559a8991811a6d))
* **data:** projects keep data of their own, in .quantika ([0229406](https://github.com/nexow-ai/quantika/commit/02294061a31c9639a26697c572f4db50ac157093))
* **desktop:** open the window filling the screen ([9498ee6](https://github.com/nexow-ai/quantika/commit/9498ee66873892ab4a3601ec2c4ea47b1e285e8c))
* **exec:** read what each venue's account holds, once ([7e7c12e](https://github.com/nexow-ai/quantika/commit/7e7c12ead9f59cfa0a22f211ad0a7414fdef5631))
* **run:** keep strategy builds shared, and a live run a project ([6c98d9d](https://github.com/nexow-ai/quantika/commit/6c98d9dd82e184ed175aadaeef91451b7d68b857))

### Bug Fixes

* **data:** close a currency's day where the next one opens ([3b77354](https://github.com/nexow-ai/quantika/commit/3b77354126c381822a37ef9c18dcf704d9c29d77))
* **data:** open a new catalog from two Quantikas at once ([a437abb](https://github.com/nexow-ai/quantika/commit/a437abb5596da5b0408c9fed593265dafb2e54fa))
* **run:** skip a line over 8 MB that a project's program prints ([0a369b8](https://github.com/nexow-ai/quantika/commit/0a369b887e4e9dad5a37ea89753d34f8c5c53778))

### Code Refactoring

* **cli:** draw any heat map with the sweep map's grid ([c63fe00](https://github.com/nexow-ai/quantika/commit/c63fe00edc60a55810fe94ae0efb7160aaf6ccba))

### Documentation

* **cli:** tell agents how to operate the Quantika they run in ([027b134](https://github.com/nexow-ai/quantika/commit/027b134790dd65ebdafb20de939f4339c51750a1))
* **cli:** tell agents to make a widget when asked for a chart ([c2b77ae](https://github.com/nexow-ai/quantika/commit/c2b77aef95f64d6c343a822597bc5d49bf4687c1))
* describe the correlation pane and Yahoo's currency closes ([e43a35c](https://github.com/nexow-ai/quantika/commit/e43a35c35b3403e9abfd8f349b7bffeb2c9ca380))
* describe the split panes, agents and widgets, and what projects keep ([f71241e](https://github.com/nexow-ai/quantika/commit/f71241ef0087fc774c3235d080031220c2d80404))
* **site:** the tour splits panes and has Claude build a widget ([a15289c](https://github.com/nexow-ai/quantika/commit/a15289c7c6b6e4054f979395f01b8eb993d75568))

### Chores

* merge dev into docs/agent-dashboard ([c0b191c](https://github.com/nexow-ai/quantika/commit/c0b191cf2dd9bfb29b3d29ae383b8818832296eb))
* merge dev into docs/agent-dashboard ([444550a](https://github.com/nexow-ai/quantika/commit/444550a2058e5cbcf0f337f4381cf11dd994070e))

## [0.23.0-dev.5](https://github.com/nexow-ai/quantika/compare/v0.23.0-dev.4...v0.23.0-dev.5) (2026-12-22)

### Documentation

* describe the split panes, agents and widgets, and what projects keep ([f71241e](https://github.com/nexow-ai/quantika/commit/f71241ef0087fc774c3235d080031220c2d80404))
* **site:** the tour splits panes and has Claude build a widget ([a15289c](https://github.com/nexow-ai/quantika/commit/a15289c7c6b6e4054f979395f01b8eb993d75568))

### Chores

* merge dev into docs/agent-dashboard ([c0b191c](https://github.com/nexow-ai/quantika/commit/c0b191cf2dd9bfb29b3d29ae383b8818832296eb))
* merge dev into docs/agent-dashboard ([444550a](https://github.com/nexow-ai/quantika/commit/444550a2058e5cbcf0f337f4381cf11dd994070e))

## [0.23.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.23.0-dev.3...v0.23.0-dev.4) (2026-12-22)

### Features

* **cli:** a Portfolio pane, and quantika-cli portfolio ([b270e97](https://github.com/nexow-ai/quantika/commit/b270e97874790d9556ca9e2524014dfdb0047c42))
* **exec:** read what each venue's account holds, once ([7e7c12e](https://github.com/nexow-ai/quantika/commit/7e7c12ead9f59cfa0a22f211ad0a7414fdef5631))

## [0.23.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.23.0-dev.2...v0.23.0-dev.3) (2026-12-22)

### Features

* **cli:** a Widget pane that shows a project's program live ([ba4f545](https://github.com/nexow-ai/quantika/commit/ba4f5454f5af40a9c8c6accf846e37fa4f6559bf))
* **cli:** agents in a terminal pane drive the app with quantika-cli app ([a049bea](https://github.com/nexow-ai/quantika/commit/a049bea75f47746126d7fbf269c7e60f5d89fdfe))
* **cli:** bots, the live runs a project keeps by name ([d48b0db](https://github.com/nexow-ai/quantika/commit/d48b0dbed2667709e7a8cd55d0e70843f09fc172))
* **cli:** keep venue keys outside projects, which name them ([4aa1ea1](https://github.com/nexow-ai/quantika/commit/4aa1ea135cca055cf92b25106ae087ea783cfc1e))
* **cli:** move panes with Alt+M, or by dropping a title on another ([03884f6](https://github.com/nexow-ai/quantika/commit/03884f6e92bfbf3cb4dc18edb823740081989b86))
* **cli:** open each project on its own data, its layout inside it ([f31cb85](https://github.com/nexow-ai/quantika/commit/f31cb85b5895f7c71853f366fba55a98f9d915df))
* **cli:** print the stored series and any symbol's bars for programs ([4376afb](https://github.com/nexow-ai/quantika/commit/4376afb818cf9ae4d69e98ac099c9000343cde70))
* **cli:** swap two panes and turn a split in the layout tree ([03f2263](https://github.com/nexow-ai/quantika/commit/03f22632a5bd43f48731ea309f9d88e0ab9a5246))
* **cli:** widgets, programs of a project's that print charts as JSON ([4c86500](https://github.com/nexow-ai/quantika/commit/4c865001d19f9569146de6ba3dafe377c3285939))
* **data:** projects keep data of their own, in .quantika ([0229406](https://github.com/nexow-ai/quantika/commit/02294061a31c9639a26697c572f4db50ac157093))
* **run:** keep strategy builds shared, and a live run a project ([6c98d9d](https://github.com/nexow-ai/quantika/commit/6c98d9dd82e184ed175aadaeef91451b7d68b857))

### Bug Fixes

* **run:** skip a line over 8 MB that a project's program prints ([0a369b8](https://github.com/nexow-ai/quantika/commit/0a369b887e4e9dad5a37ea89753d34f8c5c53778))

### Documentation

* **cli:** tell agents how to operate the Quantika they run in ([027b134](https://github.com/nexow-ai/quantika/commit/027b134790dd65ebdafb20de939f4339c51750a1))
* **cli:** tell agents to make a widget when asked for a chart ([c2b77ae](https://github.com/nexow-ai/quantika/commit/c2b77aef95f64d6c343a822597bc5d49bf4687c1))

## [0.23.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.23.0-dev.1...v0.23.0-dev.2) (2026-12-22)

### Features

* **cli:** an Alerts pane that tells when a price gets there ([f061d5a](https://github.com/nexow-ai/quantika/commit/f061d5a6e8503bc752dcb4c24bc4dad1966bd850))
* **data:** keep price alerts in the catalog, at schema version 2 ([3ae14c2](https://github.com/nexow-ai/quantika/commit/3ae14c2c86863174ecf2da54b3559a8991811a6d))
* **desktop:** open the window filling the screen ([9498ee6](https://github.com/nexow-ai/quantika/commit/9498ee66873892ab4a3601ec2c4ea47b1e285e8c))

### Bug Fixes

* **data:** close a currency's day where the next one opens ([3b77354](https://github.com/nexow-ai/quantika/commit/3b77354126c381822a37ef9c18dcf704d9c29d77))
* **data:** open a new catalog from two Quantikas at once ([a437abb](https://github.com/nexow-ai/quantika/commit/a437abb5596da5b0408c9fed593265dafb2e54fa))

## [0.23.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.22.0...v0.23.0-dev.1) (2026-12-21)

### Features

* **cli:** show how the watchlist moves together ([3f520ac](https://github.com/nexow-ai/quantika/commit/3f520ac8370d9bb27b40438c009ed10fdd2d24d8))

### Code Refactoring

* **cli:** draw any heat map with the sweep map's grid ([c63fe00](https://github.com/nexow-ai/quantika/commit/c63fe00edc60a55810fe94ae0efb7160aaf6ccba))

### Documentation

* describe the correlation pane and Yahoo's currency closes ([e43a35c](https://github.com/nexow-ai/quantika/commit/e43a35c35b3403e9abfd8f349b7bffeb2c9ca380))

## [0.22.0](https://github.com/nexow-ai/quantika/compare/v0.21.0...v0.22.0) (2026-12-21)

### Features

* **cli:** follow a symbol's trades in a tape ([21f5901](https://github.com/nexow-ai/quantika/commit/21f59012c369d905a6bf188ddcc5d1b2511c41cc))
* **cli:** map a sweep of a strategy's parameters ([b37641b](https://github.com/nexow-ai/quantika/commit/b37641ba8e0921525c4486b5ac5a58cc0784d53a))
* **cli:** replay a run or a series bar by bar ([af00943](https://github.com/nexow-ai/quantika/commit/af00943ccb7f2e54f988996bd4df7ef3c4cd5037))
* **cli:** show how much of a backtest was luck ([c7469d9](https://github.com/nexow-ai/quantika/commit/c7469d92bb6360be2212b7963658a3a5b6d8eb4f))
* **data:** say whether a live trade was bought or sold ([186af8f](https://github.com/nexow-ai/quantika/commit/186af8f420ed6cac6cb8df206e3e0c9d9ed25cc4))
* **run:** print a Monte Carlo as JSON, trade by trade ([06d276e](https://github.com/nexow-ai/quantika/commit/06d276e51d724b63478b23298b6586106c2e4ff2))
* **run:** print a symbol's live trades with quantika-cli tape ([6454741](https://github.com/nexow-ai/quantika/commit/6454741c8e17b789465cb72330fd71236d62213e))
* **run:** print a whole sweep as JSON ([707debc](https://github.com/nexow-ai/quantika/commit/707debc8a5982a09e8683daadd6a152aca88e243))

### Bug Fixes

* **cli:** draw it all again when the terminal shrinks and grows back ([3560535](https://github.com/nexow-ai/quantika/commit/35605358aa7983eddf891e9d532a56f63057adaf))
* **cli:** set a run beside holding its symbol on the same days ([8494298](https://github.com/nexow-ai/quantika/commit/8494298912b46966a4d0278a8c36cc488153d030))
* **cli:** show what is typed as the window changes size ([8b4e99b](https://github.com/nexow-ai/quantika/commit/8b4e99bf73472f6069fca56ed151d9773de992e9))

### Documentation

* describe replays ([e80ee9b](https://github.com/nexow-ai/quantika/commit/e80ee9b7e5999a2bf74666a5443dc1f0ce2e52dd))
* describe the Monte Carlo pane and mc --json ([59f4f1f](https://github.com/nexow-ai/quantika/commit/59f4f1f0b796b914ac183cc644d7d524b04dc4fe))
* describe the sweep map and sweep --json ([0077d3e](https://github.com/nexow-ai/quantika/commit/0077d3e1182f93d868cb04a01045e1ce1035d3de))
* describe watching a symbol's trades live ([0f06099](https://github.com/nexow-ai/quantika/commit/0f060990ad11ee5facb0364cb7bebe99469a1ff9))

### Tests

* **cli:** read Claude's conversation id before its pane moves ([2cd4267](https://github.com/nexow-ai/quantika/commit/2cd4267c33b237ee8c977cd157bfe50ac950339c))
* **cli:** wait for what a pane's action starts ([99a2142](https://github.com/nexow-ai/quantika/commit/99a21426a0e735f600529dddca825fef186b3cd1))

## [0.22.0-dev.4](https://github.com/nexow-ai/quantika/compare/v0.22.0-dev.3...v0.22.0-dev.4) (2026-12-21)

### Features

* **cli:** replay a run or a series bar by bar ([af00943](https://github.com/nexow-ai/quantika/commit/af00943ccb7f2e54f988996bd4df7ef3c4cd5037))

### Bug Fixes

* **cli:** draw it all again when the terminal shrinks and grows back ([3560535](https://github.com/nexow-ai/quantika/commit/35605358aa7983eddf891e9d532a56f63057adaf))
* **cli:** set a run beside holding its symbol on the same days ([8494298](https://github.com/nexow-ai/quantika/commit/8494298912b46966a4d0278a8c36cc488153d030))

### Documentation

* describe replays ([e80ee9b](https://github.com/nexow-ai/quantika/commit/e80ee9b7e5999a2bf74666a5443dc1f0ce2e52dd))

## [0.22.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.22.0-dev.2...v0.22.0-dev.3) (2026-12-21)

### Features

* **cli:** show how much of a backtest was luck ([c7469d9](https://github.com/nexow-ai/quantika/commit/c7469d92bb6360be2212b7963658a3a5b6d8eb4f))
* **run:** print a Monte Carlo as JSON, trade by trade ([06d276e](https://github.com/nexow-ai/quantika/commit/06d276e51d724b63478b23298b6586106c2e4ff2))

### Documentation

* describe the Monte Carlo pane and mc --json ([59f4f1f](https://github.com/nexow-ai/quantika/commit/59f4f1f0b796b914ac183cc644d7d524b04dc4fe))

## [0.22.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.22.0-dev.1...v0.22.0-dev.2) (2026-12-21)

### Features

* **cli:** follow a symbol's trades in a tape ([21f5901](https://github.com/nexow-ai/quantika/commit/21f59012c369d905a6bf188ddcc5d1b2511c41cc))
* **data:** say whether a live trade was bought or sold ([186af8f](https://github.com/nexow-ai/quantika/commit/186af8f420ed6cac6cb8df206e3e0c9d9ed25cc4))
* **run:** print a symbol's live trades with quantika-cli tape ([6454741](https://github.com/nexow-ai/quantika/commit/6454741c8e17b789465cb72330fd71236d62213e))

### Documentation

* describe watching a symbol's trades live ([0f06099](https://github.com/nexow-ai/quantika/commit/0f060990ad11ee5facb0364cb7bebe99469a1ff9))

### Tests

* **cli:** wait for what a pane's action starts ([99a2142](https://github.com/nexow-ai/quantika/commit/99a21426a0e735f600529dddca825fef186b3cd1))

## [0.22.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.21.0...v0.22.0-dev.1) (2026-12-21)

### Features

* **cli:** map a sweep of a strategy's parameters ([b37641b](https://github.com/nexow-ai/quantika/commit/b37641ba8e0921525c4486b5ac5a58cc0784d53a))
* **run:** print a whole sweep as JSON ([707debc](https://github.com/nexow-ai/quantika/commit/707debc8a5982a09e8683daadd6a152aca88e243))

### Bug Fixes

* **cli:** show what is typed as the window changes size ([8b4e99b](https://github.com/nexow-ai/quantika/commit/8b4e99bf73472f6069fca56ed151d9773de992e9))

### Documentation

* describe the sweep map and sweep --json ([0077d3e](https://github.com/nexow-ai/quantika/commit/0077d3e1182f93d868cb04a01045e1ce1035d3de))

### Tests

* **cli:** read Claude's conversation id before its pane moves ([2cd4267](https://github.com/nexow-ai/quantika/commit/2cd4267c33b237ee8c977cd157bfe50ac950339c))

## [0.21.0](https://github.com/nexow-ai/quantika/compare/v0.20.0...v0.21.0) (2026-12-21)

### ⚠ BREAKING CHANGES

* **cli:** panes have no tabs, so Alt+an arrow goes between panes, Alt+Shift+Left and Right split instead of resizing, and Alt+T changes what a pane shows. Shift+Left and Right and Ctrl+B now reach the program in a terminal pane. A new project asks what to show instead of starting Claude Code.

### Features

* **assets:** add dark and light 4k wallpapers ([8c411c4](https://github.com/nexow-ai/quantika/commit/8c411c4c5cba75252af1685ba3c9e705bae9168c))
* **cli:** divide the screen with a tree of splits ([3367e64](https://github.com/nexow-ai/quantika/commit/3367e6406a8e51cff4dc3086104ecf1c608b12d5))
* **cli:** give each thing a pane shows a view of its own ([8655f1b](https://github.com/nexow-ai/quantika/commit/8655f1b6370d405cd7039865a4bbcdca8d4e7f76))
* **cli:** pick what a pane shows from a grid of options ([a9f3d86](https://github.com/nexow-ai/quantika/commit/a9f3d8659c2eb60c643c963e7c1dff6576a82b8b))
* **cli:** replace the three fixed panes with one screen you split ([27d4d87](https://github.com/nexow-ai/quantika/commit/27d4d87d0ef43393e16e1a92c7ae3d45c10d4303))

### Bug Fixes

* **cli:** save the session on the way out ([0366d9c](https://github.com/nexow-ai/quantika/commit/0366d9c2e1be9c55ea0b952c44f6568297d9ad42))

### Documentation

* **site:** read the venues and agents from where they moved ([37c9e7c](https://github.com/nexow-ai/quantika/commit/37c9e7c87cd3ef8f059ecf031fed80b7e624bef3))

### Tests

* **cli:** drive the terminal app end to end in a pseudo-terminal ([1a73042](https://github.com/nexow-ai/quantika/commit/1a73042b06f9048befa86d9ab8e53e264e28a52c))

## [0.21.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.20.0...v0.21.0-dev.1) (2026-12-21)

### ⚠ BREAKING CHANGES

* **cli:** panes have no tabs, so Alt+an arrow goes between panes, Alt+Shift+Left and Right split instead of resizing, and Alt+T changes what a pane shows. Shift+Left and Right and Ctrl+B now reach the program in a terminal pane. A new project asks what to show instead of starting Claude Code.

### Features

* **assets:** add dark and light 4k wallpapers ([8c411c4](https://github.com/nexow-ai/quantika/commit/8c411c4c5cba75252af1685ba3c9e705bae9168c))
* **cli:** divide the screen with a tree of splits ([3367e64](https://github.com/nexow-ai/quantika/commit/3367e6406a8e51cff4dc3086104ecf1c608b12d5))
* **cli:** give each thing a pane shows a view of its own ([8655f1b](https://github.com/nexow-ai/quantika/commit/8655f1b6370d405cd7039865a4bbcdca8d4e7f76))
* **cli:** pick what a pane shows from a grid of options ([a9f3d86](https://github.com/nexow-ai/quantika/commit/a9f3d8659c2eb60c643c963e7c1dff6576a82b8b))
* **cli:** replace the three fixed panes with one screen you split ([27d4d87](https://github.com/nexow-ai/quantika/commit/27d4d87d0ef43393e16e1a92c7ae3d45c10d4303))

### Bug Fixes

* **cli:** save the session on the way out ([0366d9c](https://github.com/nexow-ai/quantika/commit/0366d9c2e1be9c55ea0b952c44f6568297d9ad42))

### Documentation

* **site:** read the venues and agents from where they moved ([37c9e7c](https://github.com/nexow-ai/quantika/commit/37c9e7c87cd3ef8f059ecf031fed80b7e624bef3))

### Tests

* **cli:** drive the terminal app end to end in a pseudo-terminal ([1a73042](https://github.com/nexow-ai/quantika/commit/1a73042b06f9048befa86d9ab8e53e264e28a52c))

## [0.20.0](https://github.com/nexow-ai/quantika/compare/v0.19.0...v0.20.0) (2026-12-18)

### Features

* **cli:** keep the strategies agents write in the project ([35e71f0](https://github.com/nexow-ai/quantika/commit/35e71f0efab48b6edde1c9035b620ed541ed28e9))
* **run:** run a project's own strategies from its strategies folder ([043438d](https://github.com/nexow-ai/quantika/commit/043438d6b8480ee1f876fef6bbdbc9f6d063a501))

### Code Refactoring

* **run:** move the commands and the live daemon out of the app ([2f2f4e4](https://github.com/nexow-ai/quantika/commit/2f2f4e40fe4fc8943c4a7f1b43b331d90674694b))

### Documentation

* point to the project's strategies folder instead of crates/strategies ([f69edab](https://github.com/nexow-ai/quantika/commit/f69edabc67ef8d9d3fb2fed36fbee81d77d121d8))

## [0.20.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.19.0...v0.20.0-dev.1) (2026-12-18)

### Features

* **cli:** keep the strategies agents write in the project ([35e71f0](https://github.com/nexow-ai/quantika/commit/35e71f0efab48b6edde1c9035b620ed541ed28e9))
* **run:** run a project's own strategies from its strategies folder ([043438d](https://github.com/nexow-ai/quantika/commit/043438d6b8480ee1f876fef6bbdbc9f6d063a501))

### Code Refactoring

* **run:** move the commands and the live daemon out of the app ([2f2f4e4](https://github.com/nexow-ai/quantika/commit/2f2f4e40fe4fc8943c4a7f1b43b331d90674694b))

### Documentation

* point to the project's strategies folder instead of crates/strategies ([f69edab](https://github.com/nexow-ai/quantika/commit/f69edabc67ef8d9d3fb2fed36fbee81d77d121d8))

## [0.19.0](https://github.com/nexow-ai/quantika/compare/v0.18.0...v0.19.0) (2026-12-18)

### ⚠ BREAKING CHANGES

* **desktop:** the window no longer reads a WezTerm configuration, and
has no split panes or plain-shell tabs. quantika-cli --shell, which those
used, is gone.

### Features

* **cli:** ask where projects go, and start new ones there ([7c526fd](https://github.com/nexow-ai/quantika/commit/7c526fd8db4e5d21a32674102699d30f57b285cd))
* **desktop:** open the app in a window of its own, without WezTerm ([b8da18e](https://github.com/nexow-ai/quantika/commit/b8da18ebd6ab1e35c57ceb7f2ad32b84bd8431f8))

### Bug Fixes

* **cli:** draw blocks, not pictures, inside a Terminal tab ([9181ced](https://github.com/nexow-ai/quantika/commit/9181ced4c58fb72bb3847ff8c20b9b88bbbab606))
* **cli:** keep the Quantika window's variables out of the Terminal pane ([0376e50](https://github.com/nexow-ai/quantika/commit/0376e50276226030c9ec09f42ffe6cb42ecc163e))
* **cli:** keep the settings other tabs saved ([edd0c0c](https://github.com/nexow-ai/quantika/commit/edd0c0ccc7614ede6fe9aa70f5643418f6da1a56))
* **install:** install the latest stable version, not a prerelease ([28859b4](https://github.com/nexow-ai/quantika/commit/28859b47d11fff03fe301c0fb7c9737ac65e5aaf))

### Documentation

* describe the app's own window and the projects folder ([f1ab871](https://github.com/nexow-ai/quantika/commit/f1ab87166ec06c994faa538a553f53889754bb99))

### Build System

* **deps:** drop ratatui's unused terminal backends ([3f689fe](https://github.com/nexow-ai/quantika/commit/3f689fef10b24ca7f824b3f036c683999e872c39))

### Chores

* ignore site build artifacts ([b1c2954](https://github.com/nexow-ai/quantika/commit/b1c2954593417fd86e7467a10863d82f4fc38639))
* merge main into dev ([0779a42](https://github.com/nexow-ai/quantika/commit/0779a4283f19220449340b2b78a73c50e5d3a161))

## [0.19.0-dev.3](https://github.com/nexow-ai/quantika/compare/v0.19.0-dev.2...v0.19.0-dev.3) (2026-12-18)

### Bug Fixes

* **install:** install the latest stable version, not a prerelease ([28859b4](https://github.com/nexow-ai/quantika/commit/28859b47d11fff03fe301c0fb7c9737ac65e5aaf))

## [0.19.0-dev.2](https://github.com/nexow-ai/quantika/compare/v0.19.0-dev.1...v0.19.0-dev.2) (2026-12-18)

### Bug Fixes

* **cli:** draw blocks, not pictures, inside a Terminal tab ([9181ced](https://github.com/nexow-ai/quantika/commit/9181ced4c58fb72bb3847ff8c20b9b88bbbab606))

### Build System

* **deps:** drop ratatui's unused terminal backends ([3f689fe](https://github.com/nexow-ai/quantika/commit/3f689fef10b24ca7f824b3f036c683999e872c39))

## [0.19.0-dev.1](https://github.com/nexow-ai/quantika/compare/v0.18.0...v0.19.0-dev.1) (2026-12-18)

### ⚠ BREAKING CHANGES

* **desktop:** the window no longer reads a WezTerm configuration, and
has no split panes or plain-shell tabs. quantika-cli --shell, which those
used, is gone.

### Features

* **cli:** ask where projects go, and start new ones there ([7c526fd](https://github.com/nexow-ai/quantika/commit/7c526fd8db4e5d21a32674102699d30f57b285cd))
* **desktop:** open the app in a window of its own, without WezTerm ([b8da18e](https://github.com/nexow-ai/quantika/commit/b8da18ebd6ab1e35c57ceb7f2ad32b84bd8431f8))

### Bug Fixes

* **cli:** keep the Quantika window's variables out of the Terminal pane ([0376e50](https://github.com/nexow-ai/quantika/commit/0376e50276226030c9ec09f42ffe6cb42ecc163e))
* **cli:** keep the settings other tabs saved ([edd0c0c](https://github.com/nexow-ai/quantika/commit/edd0c0ccc7614ede6fe9aa70f5643418f6da1a56))

### Documentation

* describe the app's own window and the projects folder ([f1ab871](https://github.com/nexow-ai/quantika/commit/f1ab87166ec06c994faa538a553f53889754bb99))

### Chores

* ignore site build artifacts ([b1c2954](https://github.com/nexow-ai/quantika/commit/b1c2954593417fd86e7467a10863d82f4fc38639))
* merge main into dev ([0779a42](https://github.com/nexow-ai/quantika/commit/0779a4283f19220449340b2b78a73c50e5d3a161))

## [0.18.0](https://github.com/nexow-ai/quantika/compare/v0.17.0...v0.18.0) (2026-12-17)

### Features

* **engine:** add a low-pass filter indicator ([3cb0a2d](https://github.com/nexow-ai/quantika/commit/3cb0a2d84fb02017a7be57db1276005829576920))
* **tui:** draw a low-pass filter over Monitor charts ([3015fea](https://github.com/nexow-ai/quantika/commit/3015feacad7bd3abbb80c533a199b591a94e2757))

### Documentation

* mention the Monitor's low-pass filter ([dfcf3d2](https://github.com/nexow-ai/quantika/commit/dfcf3d25e3647457f6b830cd88995ee151ec31ba))

## [0.17.1-dev.1](https://github.com/nexow-ai/quantika/compare/v0.17.0...v0.17.1-dev.1) (2026-12-17)

### Chores

* ignore site build artifacts ([b1c2954](https://github.com/nexow-ai/quantika/commit/b1c2954593417fd86e7467a10863d82f4fc38639))
* merge main into dev ([0779a42](https://github.com/nexow-ai/quantika/commit/0779a4283f19220449340b2b78a73c50e5d3a161))

## [0.17.0](https://github.com/nexow-ai/quantika/compare/v0.16.0...v0.17.0) (2026-12-16)

### Features

* **agents:** let Claude decide a run's trades ([ade368f](https://github.com/nexow-ai/quantika/commit/ade368f4e0744f105e769457c71a9da6ce6faafe))
* **cli:** fetch Binance's archived trades to replay ([c44e2ed](https://github.com/nexow-ai/quantika/commit/c44e2edd012c26f4bdaabdc6c6d0b87268104f90))
* **data:** fetch Binance's intraday history from its archive ([370db71](https://github.com/nexow-ai/quantika/commit/370db714561a867acf3e50bb2122ca9c431236d4))
* **engine:** charge each closed trade its fees ([40c2b14](https://github.com/nexow-ai/quantika/commit/40c2b14f91982a5e7cc39050138197a5bf6a62a0))
* **engine:** fill on trades where a replay has no quotes ([fa600bc](https://github.com/nexow-ai/quantika/commit/fa600bc25761b7e57fff516f839a8180d435e140))
* **engine:** tell strategies when they are warming up ([1d0802e](https://github.com/nexow-ai/quantika/commit/1d0802e6f43acebec440c0198b5ca46b3cd424ea))
* **strategies:** run the agent strategy by name ([fabc117](https://github.com/nexow-ai/quantika/commit/fabc117390e87a44a1a5569ec66d8525e2813b09))
* **tui:** sweep, walk or Monte Carlo the last backtest from Runs ([6ee63ef](https://github.com/nexow-ai/quantika/commit/6ee63ef72f20a0b090d17780ff961d70277ed73b))

### Bug Fixes

* clone and link the repo at nexow-ai/quantika ([6a281d7](https://github.com/nexow-ai/quantika/commit/6a281d7a7f23b7292e044eb7b8cbb6c352d41143))
* **engine:** count no drawdown days between two highs in a row ([86fc4ea](https://github.com/nexow-ai/quantika/commit/86fc4ea332950e1c40fe0af2697d3327ac206815))

### Documentation

* describe the agent strategy ([cb6fe52](https://github.com/nexow-ai/quantika/commit/cb6fe52880e16ed553911d1030e6bb25b23348a9))
* run sweeps from the terminal app, and mc on ticks ([f4f6689](https://github.com/nexow-ai/quantika/commit/f4f66890370f633982cf1d6af3e9a52280721894))
* say Monte Carlo trades pay their fees ([bf00a21](https://github.com/nexow-ai/quantika/commit/bf00a218ffa1bfe4ff32fa61b72860302380fc9e))
* tune strategies with sweep, walk and mc ([4b00a0e](https://github.com/nexow-ai/quantika/commit/4b00a0e2acb40fc4ab9e74180faca05a7f784081))

### Tests

* **engine:** cover metrics and indicators edge cases ([ba86dbb](https://github.com/nexow-ai/quantika/commit/ba86dbb2f64ea44a36cde72ba8172014731c3805))

## [0.16.0](https://github.com/nexow-ai/quantika/compare/v0.15.0...v0.16.0) (2026-12-15)

### Features

* **cli:** Monte Carlo a backtest's trades ([aa45ed1](https://github.com/nexow-ai/quantika/commit/aa45ed1e9e5aa7ce6aa82f294eb0a50bf36b0a4d))
* **engine:** report each closed trade's return ([d0725d3](https://github.com/nexow-ai/quantika/commit/d0725d31e49ad7469b6c1a96267589cf6dc5f7c2))

## [0.15.0](https://github.com/nexow-ai/quantika/compare/v0.14.0...v0.15.0) (2026-12-15)

### Features

* **cli:** walk a strategy's parameters forward ([a746071](https://github.com/nexow-ai/quantika/commit/a74607152e3fbe5a9c15cc51309375f6907d27e6))

### Code Refactoring

* **cli:** share a sweep's run-and-rank step ([e82b745](https://github.com/nexow-ai/quantika/commit/e82b74576d7c628e68c692d108751df0179f9f15))

## [0.14.0](https://github.com/nexow-ai/quantika/compare/v0.13.0...v0.14.0) (2026-12-15)

### Features

* **cli:** sweep a strategy's parameters on every core ([2b82dbd](https://github.com/nexow-ai/quantika/commit/2b82dbd7d571f5765e33644183a21401c15a4ffd))

### Code Refactoring

* **cli:** share a backtest's symbol and rate lookup ([57c847b](https://github.com/nexow-ai/quantika/commit/57c847ba1fe84c35d7d812769c2169144269e7e1))

## [0.13.0](https://github.com/nexow-ai/quantika/compare/v0.12.0...v0.13.0) (2026-12-15)

### Features

* **app:** ask for backtests and live runs with the form, not a command line ([1bf5eae](https://github.com/nexow-ai/quantika/commit/1bf5eaebf6b6a3e26642a2d43f1fd2a061c75be7))
* **chart:** draw lines over time, filled toward zero, with fills marked ([5660bed](https://github.com/nexow-ai/quantika/commit/5660bed61a53bf1dd08c6fa5e91a648254afcba7))
* **cli:** add a form for a backtest's or a live run's command line ([e00de0c](https://github.com/nexow-ai/quantika/commit/e00de0cc333836e986991c651bda1d929d65f0f6))
* **cli:** copy the Terminal pane's highlight with Ctrl+C ([3ca04db](https://github.com/nexow-ai/quantika/commit/3ca04db6807c43f60952a43c69089a32d61924d9))
* **cli:** draw the Quantika window's project tabs on the top row, with a menu and dragging ([a0e027b](https://github.com/nexow-ai/quantika/commit/a0e027b989cc3430aaac9c2d9034d2793bab3025))
* **desktop:** draw themes the window lacks, and their gradients, in the Quantika window ([083a683](https://github.com/nexow-ai/quantika/commit/083a683fab14bde30c976d7bc36293241602d884))
* **desktop:** keep and reopen the window's tabs, and let quantika-cli draw them ([b156f78](https://github.com/nexow-ai/quantika/commit/b156f7854e1a41dd03275908b08efb399a4aafc3))
* **footer:** show the project's git branch and changes ([3c45afd](https://github.com/nexow-ai/quantika/commit/3c45afda1ca2a601c1039f45455556d590230c78))
* **monitor:** draw charts in pixels, with volume, a cursor, zoom and scrolling ([3a808b1](https://github.com/nexow-ai/quantika/commit/3a808b16f6845f8dae8468b6befd7a52187f66d6))
* **monitor:** give the Monitor a row of actions like the Explorer's ([0fb81a6](https://github.com/nexow-ai/quantika/commit/0fb81a65f4388dca635f2ff33458d207b9e09fc6))
* **monitor:** show a run's results in pixels, and every run in a table to compare ([5301532](https://github.com/nexow-ai/quantika/commit/53015328cb88459496c79d783593d7d36d30047b))
* **popovers:** show each row's keys as a keycap ([a6d0277](https://github.com/nexow-ai/quantika/commit/a6d0277b2b027548475a57405dffd064d5385d49))
* **stats:** add a Stats popover of the data on disk, the machine and Quantika's use ([a9b1bf8](https://github.com/nexow-ai/quantika/commit/a9b1bf8dd3fbcad8df7ca44754ee6dd78c42e8af))
* **tabs:** give Terminal and Monitor tabs a right-click menu, and drag Monitor tabs ([1441061](https://github.com/nexow-ai/quantika/commit/144106107c18bb9424c342504094aa6ad92ce235))
* **terminal:** show the git branch after the directory in shell prompts ([454a78f](https://github.com/nexow-ai/quantika/commit/454a78f59db51c818e01f2f410c0d5db2aba2e79))
* **terminal:** show what each tab's agent is doing on its tab ([2c827f1](https://github.com/nexow-ai/quantika/commit/2c827f1d65b19620336a05f7ea90bdef3b961fd6))
* **theme:** add kalipso's ten new themes and gradients, and wear Quantika Steel by default ([21293cd](https://github.com/nexow-ai/quantika/commit/21293cda13f7f003a6006f1ad7fdfed5994a140a)), closes [#151A21](https://github.com/nexow-ai/quantika/issues/151A21) [#07090C](https://github.com/nexow-ai/quantika/issues/07090C)
* **welcome:** draw the Quantika logo in pixels on the welcome ([2761c92](https://github.com/nexow-ai/quantika/commit/2761c922212b04303a5ca5afa2e2132c796511bd))

### Bug Fixes

* **form:** call a live run's default mode Test account, not Testnet ([9bf75f7](https://github.com/nexow-ai/quantika/commit/9bf75f75e40aab87c92264e3f00ffa34b5f0ed95))
* **form:** call the --paper mode Simulator, not Paper ([be3739b](https://github.com/nexow-ai/quantika/commit/be3739b2c6a60fd2e4a15ed155dcf49aa0e5a2fc))
* **keymap:** send ] and [ for F1's next and previous timeframe ([2340dec](https://github.com/nexow-ai/quantika/commit/2340dec9c96f3fa3f2ef0ca8520f3cacb6471fe5))
* **term:** delete words with Ctrl+Backspace and Ctrl+Delete ([5b21afe](https://github.com/nexow-ai/quantika/commit/5b21afe68104285056a40d47971e3b1cd2961b3a))
* **term:** draw the empty Terminal pane's hint in a readable gray ([23083aa](https://github.com/nexow-ai/quantika/commit/23083aa30c11c02a80838a23a1c07dbeea44b418))
* **theme:** wear Quantika Steel on the welcome too until another theme is picked ([0242624](https://github.com/nexow-ai/quantika/commit/0242624912ea885aae2f6c6b954783419e7393b7))

### Code Refactoring

* **theme:** give the palette's colors as RGB for pixels ([6cc0d6f](https://github.com/nexow-ai/quantika/commit/6cc0d6fd64367f7ecbf26ac612e1a321aa9d38ce))

### Build System

* require Rust 1.90, which ratatui-image's sixel encoder needs ([1909b3c](https://github.com/nexow-ai/quantika/commit/1909b3c30b6c0fae7681a8f1bb24ec0718fb0caf))

### Chores

* **merge:** bring in main, with the OANDA and IBKR venues ([64f8cf3](https://github.com/nexow-ai/quantika/commit/64f8cf35645a2b945d3bc297edf9d329c485bf53))
* **merge:** bring in main, with the OANDA and IBKR venues ([1108470](https://github.com/nexow-ai/quantika/commit/1108470155ff60a1d31360f834d26cdfa84c7c2c))
* **merge:** bring in main, with the OANDA and IBKR venues ([b57d52a](https://github.com/nexow-ai/quantika/commit/b57d52a0e6f37f4ac56fca72411dc167a7ae529d))
* **merge:** bring in main, with the OANDA and IBKR venues ([b30caed](https://github.com/nexow-ai/quantika/commit/b30caed075c91de60799bb6179bf25ab5b522f4e))
* **merge:** bring in main, with the OANDA and IBKR venues ([75f6d8b](https://github.com/nexow-ai/quantika/commit/75f6d8baeb0800a81594c150e97ad8e643e4789a))
* **merge:** bring in main, with the OANDA and IBKR venues ([68bd4e1](https://github.com/nexow-ai/quantika/commit/68bd4e16178a1798cbc6a41ee7ad876e7a1ab427))
* **merge:** bring in main, with the OANDA and IBKR venues ([cf716ca](https://github.com/nexow-ai/quantika/commit/cf716ca67fe563620e33497e1fd4b11570ba152f))
* **merge:** bring in main, with the OANDA and IBKR venues ([2b38a14](https://github.com/nexow-ai/quantika/commit/2b38a1430d9c48f50de80f412cd87db1eb035292))
* **merge:** bring in main, with the OANDA and IBKR venues ([bbadfce](https://github.com/nexow-ai/quantika/commit/bbadfce1ea37ed108e722d5a9fa0dbc1b759fb79))
* **merge:** bring in main, with the OANDA and IBKR venues ([b987246](https://github.com/nexow-ai/quantika/commit/b9872466d496f44fc309daac92939ed13ea39f3f))
* **merge:** bring in the form's Test account and Simulator modes ([1d211df](https://github.com/nexow-ai/quantika/commit/1d211dfd8ae8200f9c73fbed200fa33e28e466d1))

## [0.12.0](https://github.com/nexow-ai/quantika/compare/v0.11.0...v0.12.0) (2026-12-15)

### Features

* **cli:** fetch, chart and trade ibkr: symbols ([a0651e3](https://github.com/nexow-ai/quantika/commit/a0651e34b66a95c8f0d223e6e1680a89807137fd))
* **data:** fetch and poll US stock bars from Interactive Brokers ([4e97637](https://github.com/nexow-ai/quantika/commit/4e9763793fa16c0511786c721e52f43143b4b81c))
* **exec:** trade US stocks through Interactive Brokers ([5f5702e](https://github.com/nexow-ai/quantika/commit/5f5702e5344ffebfd037d55d78e8eb9e3f262029))

### Code Refactoring

* **data:** share the bar poll schedule between feeds ([8655f0c](https://github.com/nexow-ai/quantika/commit/8655f0ceaee3fa3a852addf4ca95cfa6389fda64))

## [0.11.0](https://github.com/nexow-ai/quantika/compare/v0.10.0...v0.11.0) (2026-12-15)

### Features

* **cli:** add the oanda command and an OANDA account tab ([f2a3bfc](https://github.com/nexow-ai/quantika/commit/f2a3bfc0e2f88c5d4214b3b8485d1993182daf73))
* **cli:** fetch, backtest and run live on oanda: symbols ([f96abfa](https://github.com/nexow-ai/quantika/commit/f96abfaaed5c8721f7febe20be7b9c443f5afecd))
* **data:** add OANDA v20 data, practice and live ([8fb2679](https://github.com/nexow-ai/quantika/commit/8fb26794c31afd795d040479ec2c94e4dd210611))
* **exec:** trade OANDA practice and live accounts ([4800712](https://github.com/nexow-ai/quantika/commit/48007127a695e6e88134f31d136e53dc1280be35))

### Documentation

* document the OANDA venue ([aa21681](https://github.com/nexow-ai/quantika/commit/aa21681e6d8701e6c044d78ca85d000913f0f6b6))
* **site:** list OANDA among the venues ([325f330](https://github.com/nexow-ai/quantika/commit/325f330654cd2efd1ba7986c37599badae6e203d))

## [0.10.0](https://github.com/nexow-ai/quantika/compare/v0.9.0...v0.10.0) (2026-12-15)

### Features

* **cli:** fetch, chart and trade alpaca: symbols ([ae9d068](https://github.com/nexow-ai/quantika/commit/ae9d0686e2692e61bd892f01f6de9d27e2c566cb))
* **core:** read and write RFC 3339 times ([d4decd4](https://github.com/nexow-ai/quantika/commit/d4decd4aed8124f070686516f5266f1cc82c4a27))
* **data:** add Alpaca US stocks' bars and live feed ([ac8c2a3](https://github.com/nexow-ai/quantika/commit/ac8c2a3786359a25d5e3077aace5af5f4ddaa130))
* **exec:** trade US stocks at Alpaca ([9b7e093](https://github.com/nexow-ai/quantika/commit/9b7e09378a65fcd5e7b3399ae6ea3c034365f3fe))

## [0.9.0](https://github.com/nexow-ai/quantika/compare/v0.8.1...v0.9.0) (2026-12-15)

### Features

* **cli:** fetch, chart and trade hyperliquid: symbols ([87f3d87](https://github.com/nexow-ai/quantika/commit/87f3d87c6fa312d0d39205b8c78753756279ba36))
* **data:** add Hyperliquid perpetuals' bars and live feed ([adb37a4](https://github.com/nexow-ai/quantika/commit/adb37a42839ba0a696a0acd27c5d6e2172b34886))
* **exec:** trade Hyperliquid perpetuals ([c233406](https://github.com/nexow-ai/quantika/commit/c2334065366d20912f2ed9301d80b3a5cba6564e))

### Code Refactoring

* **data:** share the missed-bar catch-up between live feeds ([2f49432](https://github.com/nexow-ai/quantika/commit/2f4943236883671fadb2a1aa3aeef23846970e89))
* **exec:** share account reconciliation between venues ([58c7f73](https://github.com/nexow-ai/quantika/commit/58c7f73289beb9067e81b6120e23933d4ca24f4b))

## [0.8.1](https://github.com/nexow-ai/quantika/compare/v0.8.0...v0.8.1) (2026-12-14)

### Bug Fixes

* **site:** match the Nexow footer logo size to kalipso.sh ([842ae1f](https://github.com/nexow-ai/quantika/commit/842ae1feb9317f5e0558c30c0c68307d66d46759))

## [0.8.0](https://github.com/nexow-ai/quantika/compare/v0.7.0...v0.8.0) (2026-12-14)

### Features

* **site:** credit Nexow in the footer ([84ce4a3](https://github.com/nexow-ai/quantika/commit/84ce4a336685a3839bee74fa23d90ee231afc928))

### Bug Fixes

* **exec:** take what is left of orders filled while disconnected ([3aa70d3](https://github.com/nexow-ai/quantika/commit/3aa70d3e221def36ab02a3136ccf6f89c00a2e6c))
* **live:** keep deposits and withdrawals out of the drawdown limit ([ae3f754](https://github.com/nexow-ai/quantika/commit/ae3f754e3ea735be6711085cca057b51a490ee35))

## [0.7.0](https://github.com/alexcolls/quantika/compare/v0.6.0...v0.7.0) (2026-12-14)

### Features

* **cli:** require a budget and a drawdown limit on mainnet ([e062cb2](https://github.com/alexcolls/quantika/commit/e062cb29240bc366326368906d7ba9de1150380d))

### Code Refactoring

* **cli:** parse a live run's words in one place ([b8c147d](https://github.com/alexcolls/quantika/commit/b8c147d4128c95d72c597c0c5552e5f5526f674b))

## [0.6.0](https://github.com/alexcolls/quantika/compare/v0.5.1...v0.6.0) (2026-12-14)

### Features

* **install:** add a one-line installer ([2329d02](https://github.com/alexcolls/quantika/commit/2329d021c17c0a089ea40d4196d34706995916d0))
* **site:** add the quantika.trade website ([979e38c](https://github.com/alexcolls/quantika/commit/979e38c3a2dec05d80256ac00325fca37680edc7))

### Documentation

* **readme:** rewrite the README after the website ([c543fa1](https://github.com/alexcolls/quantika/commit/c543fa19342b089f10ed7cd9de60483ff599c12c))

### Continuous Integration

* **site:** check the website builds from the repo ([1a13704](https://github.com/alexcolls/quantika/commit/1a1370436109453c5445666edaeaadac631ab02c))

## [0.5.1](https://github.com/alexcolls/quantika/compare/v0.5.0...v0.5.1) (2026-12-14)

### Code Refactoring

* **cli:** draw the terminal pane with vt100 0.18 itself ([c5ffeb8](https://github.com/alexcolls/quantika/commit/c5ffeb8e3a458ff866ba92e46f21f40da94b8e59))

### Build System

* **deps:** bump vt100 from 0.16.2 to 0.18.1 ([7237629](https://github.com/alexcolls/quantika/commit/7237629d40eabbc295cce19e480484c1563dd245))

## [0.5.0](https://github.com/alexcolls/quantika/compare/v0.4.1...v0.5.0) (2026-12-14)

### Features

* **cli:** print the version with --version ([112df16](https://github.com/alexcolls/quantika/commit/112df16c299ffd571b74bd9bdac0e1fc8798550b))
* **cli:** set a run's budget and drawdown limit ([8bf2d96](https://github.com/alexcolls/quantika/commit/8bf2d962f142151042ef10deb580168dd248af02))
* **engine:** stop a run at its drawdown limit or on an account past its budget ([25392e5](https://github.com/alexcolls/quantika/commit/25392e5d9534d5f59e6ce7f770abaa96038bac49))
* **engine:** trade within a budget ([b84325d](https://github.com/alexcolls/quantika/commit/b84325dd98a94bd585a93f610a7cfcfc917c9899))

## [0.4.1](https://github.com/alexcolls/quantika/compare/v0.4.0...v0.4.1) (2026-12-14)

### Documentation

* cover account reconciliation and fetching missed bars ([0194844](https://github.com/alexcolls/quantika/commit/0194844861a3ed5e048150ba7a4896b8d357fa81)), closes [#10](https://github.com/alexcolls/quantika/issues/10) [#10](https://github.com/alexcolls/quantika/issues/10)

## [0.4.0](https://github.com/alexcolls/quantika/compare/v0.3.0...v0.4.0) (2026-12-14)

### Features

* **desktop:** install a menu entry with the app icon ([300a95a](https://github.com/alexcolls/quantika/commit/300a95a3a4b205b4a0639cd37eb768616271f170))

### Documentation

* **readme:** show the logo, and the brand assets with the app icon ([e798858](https://github.com/alexcolls/quantika/commit/e79885875fd6dbab5fd29fda1c0e73bd23fdf67b))

### Chores

* **brand:** add the logo, app icon and social preview ([ab6a45a](https://github.com/alexcolls/quantika/commit/ab6a45acd3e59a9761ad35b26e15df6d28e70dab))

## [0.3.0](https://github.com/alexcolls/quantika/compare/v0.2.0...v0.3.0) (2026-12-14)

### Features

* **data:** fetch the bars a live feed missed from REST ([1e6821e](https://github.com/alexcolls/quantika/commit/1e6821ead33e24ce80287f60213bd9ba4ba11ad5))
* **engine:** place no orders on a bar a newer one has replaced ([c9c8647](https://github.com/alexcolls/quantika/commit/c9c8647bbc6f2d287428855e335e67b0b376588f))
* **engine:** take a live venue's account as the run's own ([7e7cc3a](https://github.com/alexcolls/quantika/commit/7e7cc3a91282498e9d1b8082e9033818a7f9026f))
* **exec:** start live runs from the Binance account and read it again on reconnect ([45dcaa1](https://github.com/alexcolls/quantika/commit/45dcaa1dc4779fc941452f27ac36705c5551fa47))

### Documentation

* cover replaying recorded ticks and filling orders on them ([525836b](https://github.com/alexcolls/quantika/commit/525836b92a059d418752ac59eb42342855bd9b1d)), closes [#7](https://github.com/alexcolls/quantika/issues/7)

## [0.2.0](https://github.com/alexcolls/quantika/compare/v0.1.0...v0.2.0) (2026-12-14)

### Features

* **cli:** backtest over recorded ticks ([5f3e67c](https://github.com/alexcolls/quantika/commit/5f3e67cd8e178715cbdfd713051d7ace6297e31c))
* **cli:** follow live runs in a Monitor tab ([ab56492](https://github.com/alexcolls/quantika/commit/ab564922762d71f86667a9426afa53c042ce6363))
* **cli:** rebuild the TUI as Explorer, Terminal and Monitor panes ([0d2d827](https://github.com/alexcolls/quantika/commit/0d2d827c49c793ec8ceb84eec420ac154c13700c))
* **data:** add a tick store and recorder ([687e80f](https://github.com/alexcolls/quantika/commit/687e80fe83b8c7fc23b27446551341805a4af0f1))
* **data:** record live feeds' ticks ([f230ae4](https://github.com/alexcolls/quantika/commit/f230ae4086977576a21e03045d079224838d33eb))
* **desktop:** open projects in window tabs ([14e038a](https://github.com/alexcolls/quantika/commit/14e038af28ef9801eb90923a920e744b2879146a))
* **engine:** fill simulated orders on ticks ([a6a7a68](https://github.com/alexcolls/quantika/commit/a6a7a6862304ed23dec38c26305d0da4b70d9928))
* **engine:** replay recorded ticks merged with bars ([a2060f6](https://github.com/alexcolls/quantika/commit/a2060f6a0f89495a689c5c0eb673c06ec240592a))

### Code Refactoring

* **cli:** pick Yahoo or Binance history by the symbol's venue ([5099057](https://github.com/alexcolls/quantika/commit/5099057f3b014b45e314b9d8bd53d44839431cfd))

### Documentation

* add contributing and security policies ([24e9d8e](https://github.com/alexcolls/quantika/commit/24e9d8e5baf44e8dcf0f49ce0942b373bc86fbbf))
* add the architecture, data, strategies and live trading guides ([25c9dca](https://github.com/alexcolls/quantika/commit/25c9dca51fe0eacf1d47fb384fc8ebeca9e0ebc8))
* **data:** don't link the private FLUSH_EVERY from Recorder's docs ([1437397](https://github.com/alexcolls/quantika/commit/1437397f32c0afb3553ad143c05a10990cec9c37))
* **readme:** rewrite as a tour with commands, layout and a docs index ([25047ce](https://github.com/alexcolls/quantika/commit/25047ce3bf5f7d86f56ca12ed5d187e9a824f882))

### Tests

* **cli:** run quantika-cli end to end against a catalog of its own ([3e55bb9](https://github.com/alexcolls/quantika/commit/3e55bb94322d331eda49862e973bb72af79b3bbe))

### Build System

* add a Makefile that runs the CI gate, and an editorconfig ([176e3fb](https://github.com/alexcolls/quantika/commit/176e3fb2ed4781627dfbce52ba76aa7b5239e0f5))
* **deps:** add the crates for the TUI's terminal pane ([4f288e4](https://github.com/alexcolls/quantika/commit/4f288e4082907d649e0e183eb550eb5dc447c4f4))

### Continuous Integration

* check pull requests with lint, unit, e2e, msrv and audit lanes ([cca7a8b](https://github.com/alexcolls/quantika/commit/cca7a8b4445d6b839c455986d4adf9263297d763))
* check that titles and commits are Conventional Commits ([59b708a](https://github.com/alexcolls/quantika/commit/59b708a7c8709c3bc58f335cc7c9d9cdaee7503d))
* release every green push with semantic-release ([68f653e](https://github.com/alexcolls/quantika/commit/68f653e893e56b41b01b665dcbb19b8c67ae92cd))

## 0.1.0 (2026-12-13)

### Features

* **cli:** add fetch, ls, backtest and bench commands and the TUI ([f8b55e4](https://github.com/alexcolls/quantika/commit/f8b55e4af4e52c24dd3938895c10bb1075b4b8f9))
* **cli:** add the live command and Binance symbols ([a3454c2](https://github.com/alexcolls/quantika/commit/a3454c23c5836414ededad8a70b37494f61f0a42))
* **cli:** add the Live tab ([cd04576](https://github.com/alexcolls/quantika/commit/cd0457624c23761b8116348c9934f77edfcbeffb))
* **cli:** serve live runs on a Unix socket ([ab1ba4e](https://github.com/alexcolls/quantika/commit/ab1ba4ea19482948ad9f07f8fe5cca0723b07fa5))
* **cli:** start live runs as processes the Live tab attaches to ([680ea6c](https://github.com/alexcolls/quantika/commit/680ea6c927efe8349b5857812678bd066a907a0e))
* **cli:** time each bench stage three times and show best and median ([09a18b4](https://github.com/alexcolls/quantika/commit/09a18b4b0d204a7c266f65ed906e3d93a142f5cd))
* **core:** add fixed-point numbers, time, instruments, bars and orders ([1f80ef7](https://github.com/alexcolls/quantika/commit/1f80ef7292c7e1e4c88196805be60659c395fd02))
* **data:** add Binance spot and USD-M history and live market feed ([86a23e5](https://github.com/alexcolls/quantika/commit/86a23e5edb59e87da93e6b1fcf36e0df3f3e4718))
* **data:** add mmap bar store, SQLite catalog and Yahoo connector ([309af95](https://github.com/alexcolls/quantika/commit/309af954ae462ab6dc2204647761ed24191e6dc8))
* **data:** let an app take connector notes instead of stderr ([83f0dcd](https://github.com/alexcolls/quantika/commit/83f0dcdf06c00f4143e88d2df461c9d30ba2b117))
* **desktop:** add WezTerm launcher that runs quantika-cli in the user's config ([8345296](https://github.com/alexcolls/quantika/commit/8345296842cb177a1e4f894da4aaeffde73ad44e))
* **engine:** add event-driven backtest engine ([24e4886](https://github.com/alexcolls/quantika/commit/24e4886c026c0eed6de6c82c0da757a96201c3fc))
* **engine:** trade live on a channel of events through a venue ([4a2c64b](https://github.com/alexcolls/quantika/commit/4a2c64bccd7682dd72f300834b4f113066d8e06c))
* **exec:** place and cancel Binance orders over the WebSocket API ([dd2a168](https://github.com/alexcolls/quantika/commit/dd2a16847513cd0c1efea0c505cc85994997ec54))
* **strategies:** add buy-and-hold, SMA crossover and a registry ([562b422](https://github.com/alexcolls/quantika/commit/562b42278212e40851477919a2220450c2f9c753))
* **strategies:** start registered strategies live ([56f310e](https://github.com/alexcolls/quantika/commit/56f310ec93f7bab0dc97d6ec796f31f071d10cbb))

### Bug Fixes

* **core:** print prices, quantities and money exactly ([e0daaaf](https://github.com/alexcolls/quantika/commit/e0daaaf38171f13fb49f75eedd14d89dd18fd5ee))

### Performance Improvements

* **engine:** pack the replay heap key into one u128 ([7299d13](https://github.com/alexcolls/quantika/commit/7299d13a19905bfe05f5ec42c686fec41f4d611a))
* **engine:** sum gross exposure in submit only for orders that add exposure ([429ff9e](https://github.com/alexcolls/quantika/commit/429ff9e5cc59d9b9e5d9b4adbd9aae8bffdcada0))

### Code Refactoring

* **cli:** run the live command on a stop flag and callbacks ([f784737](https://github.com/alexcolls/quantika/commit/f7847375cb68b1bac21a90bf971be877da9e52c2))
* **data:** share History and the curl fetch between connectors ([5f7c14a](https://github.com/alexcolls/quantika/commit/5f7c14a8537a79f7530fdc686ad57db5344b34e5))

### Build System

* add cargo workspace with a release profile tuned for speed ([8e6d184](https://github.com/alexcolls/quantika/commit/8e6d184bc299d37f53f22269af7ceeb42c79cc4e))

### Chores

* **skills:** add ml4t backtesting and research skills ([9c43188](https://github.com/alexcolls/quantika/commit/9c4318835b98ddabb850fd229f0a5516ca9194b9))
* **skills:** add rust-low-latency skill ([e00b026](https://github.com/alexcolls/quantika/commit/e00b026242918dd69c6efb50f9670dce28256825))
