<template>
	<div ref="rootEl" class="flex flex-col gap-6">
		<div class="settings-search sticky top-0 z-30 -mx-6 bg-bg-raised px-6 pb-2 pt-3">
			<div v-if="modlexSettingsSearchVisible" class="flex items-center gap-2">
				<input
					v-model="searchQuery"
					type="search"
					class="console-text-input min-w-0 flex-1"
					:placeholder="formatMessage(messages.searchPlaceholder)"
					autocomplete="off"
					spellcheck="false"
				/>
				<Button
					v-tooltip="formatMessage(messages.hideSearch)"
					type="outlined"
					size="sm"
					native-type="button"
					@click="hideSearch"
				>
					<XIcon aria-hidden="true" />
				</Button>
			</div>
			<div v-else class="flex justify-end">
				<Button
					type="outlined"
					size="sm"
					native-type="button"
					@click="modlexSettingsSearchVisible = true"
				>
					<SearchIcon aria-hidden="true" /> {{ formatMessage(messages.search) }}
				</Button>
			</div>
		</div>
		<p v-if="searchQuery.trim() && searchEmpty" class="settings-section__desc">
			{{ formatMessage(messages.noResults, { query: searchQuery.trim() }) }}
		</p>
		<Transition name="settings-notice-fade">
			<div v-if="inlineNotice" class="settings-notice sticky top-16 z-20 mx-auto">
				{{ inlineNotice }}
			</div>
		</Transition>

		<!-- Внешний вид -->
		<div
			class="settings-section"
			data-settings-anchor="appearance"
			data-settings-keywords="внешний вид интерфейс оформление панель панели стекло стеклянный прозрачность прозрачные размытие блюр скрыть убрать вкладка серверы сервера музыка агент ии друзья правая панель плашка аккаунт боковое меню сайдбар старый дизайн классика классический окно настроек плюш логотип волк лого синхронизация modrinth новый год новогоднее снег снегопад виньетка праздник"
			data-settings-label="Внешний вид"
		>
			<h2 class="settings-section__title">{{ formatMessage(messages.appearance) }}</h2>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.hideServers) }}</h3>
					<p class="setting-row__desc">{{ formatMessage(messages.hideServersDescription) }}</p>
				</div>
				<Toggle v-model="modlexHideServers" />
			</div>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.hideSync) }}</h3>
					<p class="setting-row__desc">
						{{ formatMessage(messages.hideSyncDescription) }}
					</p>
				</div>
				<Toggle v-model="modlexHideSyncMenu" />
			</div>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.wolf) }}</h3>
					<p class="setting-row__desc">
						{{ formatMessage(messages.wolfDescription) }}
					</p>
				</div>
				<Toggle v-model="modlexShowWolfLogo" />
			</div>
			<!--
			<div v-if="musicFeatureEnabled" class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">Скрыть вкладку "Музыка"</h3>
					<p class="setting-row__desc">
						Убирает кнопку музыкального плеера мода ModLEX Core из бокового меню.
					</p>
				</div>
				<Toggle v-model="modlexHideMusicTab" />
			</div>
			-->
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.hideAi) }}</h3>
					<p class="setting-row__desc">
						{{ formatMessage(messages.hideAiDescription) }}
					</p>
				</div>
				<Toggle v-model="modlexHideAiAgent" />
			</div>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.hideFriends) }}</h3>
					<p class="setting-row__desc">{{ formatMessage(messages.hideFriendsDescription) }}</p>
				</div>
				<Toggle v-model="modlexHideFriends" />
			</div>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.hideSidebar) }}</h3>
					<p class="setting-row__desc">
						{{ formatMessage(messages.hideSidebarDescription) }}
					</p>
				</div>
				<Toggle v-model="modlexHideRightSidebar" />
			</div>
			<div v-if="modlexHideRightSidebar" class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.hideWidget) }}</h3>
					<p class="setting-row__desc">
						{{ formatMessage(messages.hideWidgetDescription) }}
					</p>
				</div>
				<Toggle v-model="modlexHideFloatingAccountWidget" />
			</div>
			<div v-if="modlexHideRightSidebar" class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.glass) }}</h3>
					<p class="setting-row__desc">
						{{ formatMessage(messages.glassDescription) }}
					</p>
				</div>
				<Toggle v-model="modlexFloatingGlassEffect" />
			</div>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.navGlass) }}</h3>
					<p class="setting-row__desc">
						{{ formatMessage(messages.navGlassDescription) }}
					</p>
				</div>
				<Toggle v-model="modlexNavGlassEnabled" />
			</div>
			<div v-if="modlexNavGlassEnabled" class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.panelOpacity) }}</h3>
				</div>
				<div class="modlex-slider">
					<Slider v-model="modlexNavGlassOpacityPct" :min="15" :max="100" :step="5" unit="%" />
				</div>
			</div>
			<div v-if="modlexNavGlassEnabled" class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.panelBlur) }}</h3>
				</div>
				<div class="modlex-slider">
					<Slider v-model="modlexNavGlassBlur" :min="0" :max="40" :step="1" unit="px" />
				</div>
			</div>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.classic) }}</h3>
					<p class="setting-row__desc">
						{{ formatMessage(messages.classicDescription) }}
					</p>
				</div>
				<Toggle v-model="modlexClassicSettings" />
			</div>
			<template v-if="newYearSettingsAvailable">
				<div class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">{{ formatMessage(messages.newYearSkin) }}</h3>
						<p class="setting-row__desc">
							{{ formatMessage(messages.newYearSkinDescription) }}
						</p>
					</div>
					<Toggle :model-value="newYearActive" @update:model-value="setNewYearSkin" />
				</div>
				<template v-if="newYearActive">
					<div class="setting-row">
						<div class="setting-row__info">
							<h3 class="setting-row__label">{{ formatMessage(messages.newYearSnow) }}</h3>
							<p class="setting-row__desc">
								{{ formatMessage(messages.newYearSnowDescription) }}
							</p>
						</div>
						<Toggle v-model="modlexNewYearSnow" />
					</div>
					<div class="setting-row">
						<div class="setting-row__info">
							<h3 class="setting-row__label">{{ formatMessage(messages.newYearDecor) }}</h3>
							<p class="setting-row__desc">
								{{ formatMessage(messages.newYearDecorDescription) }}
							</p>
						</div>
						<Toggle v-model="modlexNewYearDecor" />
					</div>
				</template>
				<div v-if="isDevMode" class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">{{ formatMessage(messages.newYearReset) }}</h3>
						<p class="setting-row__desc">
							{{ formatMessage(messages.newYearResetDescription) }}
						</p>
					</div>
					<Button type="outlined" native-type="button" @click="resetNewYearGreetingForDev">
						{{ formatMessage(messages.newYearResetButton) }}
					</Button>
				</div>
			</template>
		</div>

		<!-- Акцентный цвет -->
		<div
			class="settings-section"
			data-settings-anchor="colors"
			data-settings-keywords="цвет цвета акцент акцентный вся тема автотема подстройка авто автоцвет под обои тема темы оформление тёмная светлая тёмный светлый кнопки текст иконки иконка фон обводка граница рамка код темы поделиться экспорт импорт скопировать"
			data-settings-label="Цвета"
		>
			<h2 class="settings-section__title">
				{{
					formatMessage({ id: 'app.modlex.settings.accent-color', defaultMessage: 'Accent color' })
				}}
			</h2>
			<p class="settings-section__desc">
				{{
					formatMessage({
						id: 'app.modlex.settings.customize-buttons-links-and-selections-instead-of-the-default-purple',
						defaultMessage:
							'Customize buttons, links and selections instead of the default purple.',
					})
				}}
			</p>
			<div
				class="setting-row"
				:class="{ 'modlex-locked': modlexAutoThemeFromWallpaper || modlexAutoAccentFromWallpaper }"
				:inert="modlexAutoThemeFromWallpaper || modlexAutoAccentFromWallpaper"
			>
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{ formatMessage({ id: 'app.modlex.settings.color', defaultMessage: 'Color' }) }}
					</h3>
					<p class="setting-row__desc">
						{{ modlexAccentColor || formatMessage(notices.defaultColor) }}
					</p>
				</div>
				<div class="flex items-center gap-2">
					<input
						type="color"
						class="color-picker"
						:value="accentColorForPicker"
						@input="modlexAccentColor = ($event.target as HTMLInputElement).value"
					/>
					<Button
						v-if="modlexAccentColor"
						type="outlined"
						size="sm"
						native-type="button"
						@click="modlexAccentColor = ''"
						>{{
							formatMessage({ id: 'app.modlex.settings.reset', defaultMessage: 'Reset' })
						}}</Button
					>
				</div>
			</div>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.adapt-theme-colors-to-wallpaper',
								defaultMessage: 'Adapt theme colors to wallpaper',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.adapt-the-accent-background-panels-dividers-text-and-icons-to-wallpaper-colors',
								defaultMessage:
									'Adapt the accent, background, panels, dividers, text and icons to wallpaper colors.',
							})
						}}
					</p>
				</div>
				<Toggle v-model="modlexAutoThemeFromWallpaper" />
			</div>
			<div
				class="setting-row"
				:class="{ 'modlex-locked': modlexAutoThemeFromWallpaper }"
				:inert="modlexAutoThemeFromWallpaper"
			>
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.adapt-accent-to-wallpaper',
								defaultMessage: 'Adapt accent to wallpaper',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.use-an-accent-from-the-launcher-background-supports-images-gifs-and-video',
								defaultMessage:
									'Use an accent from the launcher background. Supports images, GIFs and video.',
							})
						}}<template v-if="modlexAutoAccentFromWallpaper">
							{{
								modlexWallpaperAccent
									? 'Сейчас: ' + modlexWallpaperAccent
									: 'Цвет из этих обоев вытащить не получилось.'
							}}
						</template>
					</p>
				</div>
				<Toggle v-model="modlexAutoAccentFromWallpaper" />
			</div>

			<Button
				type="outlined"
				size="sm"
				native-type="button"
				class="!mt-3"
				@click="showAdvancedTheme = !showAdvancedTheme"
			>
				{{ showAdvancedTheme ? 'Скрыть расширенные настройки' : 'Расширенные настройки' }}
			</Button>

			<div v-if="showAdvancedTheme" class="advanced-theme">
				<p class="settings-section__desc">
					{{
						formatMessage({
							id: 'app.modlex.settings.customize-interface-colors-leave-a-color-empty-to-use-the-theme-default',
							defaultMessage:
								'Customize interface colors. Leave a color empty to use the theme default.',
						})
					}}
				</p>

				<div
					class="setting-row"
					:class="{ 'modlex-locked': modlexAutoThemeFromWallpaper }"
					:inert="modlexAutoThemeFromWallpaper"
				>
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({
									id: 'app.modlex.settings.background',
									defaultMessage: 'Background',
								})
							}}
						</h3>
						<p class="setting-row__desc">
							{{
								formatMessage({
									id: 'app.modlex.settings.main-content-background',
									defaultMessage: 'Main content background:',
								})
							}}{{ modlexBgColor ? modlexBgColor : 'стандартный цвет темы' }}
						</p>
					</div>
					<div class="flex items-center gap-2">
						<input
							type="color"
							class="color-picker"
							:value="modlexBgColor || DEFAULT_BG"
							@input="modlexBgColor = ($event.target as HTMLInputElement).value"
						/>
						<Button
							v-if="modlexBgColor"
							type="outlined"
							size="sm"
							native-type="button"
							@click="modlexBgColor = ''"
							>{{
								formatMessage({ id: 'app.modlex.settings.reset', defaultMessage: 'Reset' })
							}}</Button
						>
					</div>
				</div>

				<div
					class="setting-row"
					:class="{ 'modlex-locked': modlexAutoThemeFromWallpaper }"
					:inert="modlexAutoThemeFromWallpaper"
				>
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({
									id: 'app.modlex.settings.panels-and-cards',
									defaultMessage: 'Panels and cards',
								})
							}}
						</h3>
						<p class="setting-row__desc">
							{{
								formatMessage({
									id: 'app.modlex.settings.instance-cards-buttons-sidebars-and-settings',
									defaultMessage: 'Instance cards, buttons, sidebars and settings:',
								})
							}}{{ modlexPanelColor ? modlexPanelColor : 'стандартный цвет темы' }}
						</p>
					</div>
					<div class="flex items-center gap-2">
						<input
							type="color"
							class="color-picker"
							:value="modlexPanelColor || DEFAULT_PANEL"
							@input="modlexPanelColor = ($event.target as HTMLInputElement).value"
						/>
						<Button
							v-if="modlexPanelColor"
							type="outlined"
							size="sm"
							native-type="button"
							@click="modlexPanelColor = ''"
							>{{
								formatMessage({ id: 'app.modlex.settings.reset', defaultMessage: 'Reset' })
							}}</Button
						>
					</div>
				</div>

				<div
					class="setting-row"
					:class="{ 'modlex-locked': modlexAutoThemeFromWallpaper }"
					:inert="modlexAutoThemeFromWallpaper"
				>
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{ formatMessage({ id: 'app.modlex.settings.text', defaultMessage: 'Text' }) }}
						</h3>
						<p class="setting-row__desc">
							{{ modlexTextColor || formatMessage(notices.defaultColor) }}
						</p>
					</div>
					<div class="flex items-center gap-2">
						<input
							type="color"
							class="color-picker"
							:value="modlexTextColor || DEFAULT_TEXT"
							@input="modlexTextColor = ($event.target as HTMLInputElement).value"
						/>
						<Button
							v-if="modlexTextColor"
							type="outlined"
							size="sm"
							native-type="button"
							@click="modlexTextColor = ''"
							>{{
								formatMessage({ id: 'app.modlex.settings.reset', defaultMessage: 'Reset' })
							}}</Button
						>
					</div>
				</div>

				<div class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({
									id: 'app.modlex.settings.text-outline',
									defaultMessage: 'Text outline',
								})
							}}
						</h3>
						<p class="setting-row__desc">
							{{
								formatMessage({
									id: 'app.modlex.settings.add-an-outline-around-text-throughout-the-app',
									defaultMessage: 'Add an outline around text throughout the app.',
								})
							}}
						</p>
					</div>
					<Toggle v-model="modlexTextOutlineEnabled" />
				</div>

				<div v-if="modlexTextOutlineEnabled" class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({
									id: 'app.modlex.settings.text-outline-color',
									defaultMessage: 'Text outline color',
								})
							}}
						</h3>
					</div>
					<input v-model="modlexTextOutlineColor" type="color" class="color-picker" />
				</div>

				<div
					class="setting-row"
					:class="{ 'modlex-locked': modlexAutoThemeFromWallpaper }"
					:inert="modlexAutoThemeFromWallpaper"
				>
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{ formatMessage({ id: 'app.modlex.settings.icons', defaultMessage: 'Icons' }) }}
						</h3>
						<p class="setting-row__desc">
							{{ modlexIconColor || formatMessage(notices.defaultColor) }}
						</p>
					</div>
					<div class="flex items-center gap-2">
						<input
							type="color"
							class="color-picker"
							:value="modlexIconColor || DEFAULT_ICON"
							@input="modlexIconColor = ($event.target as HTMLInputElement).value"
						/>
						<Button
							v-if="modlexIconColor"
							type="outlined"
							size="sm"
							native-type="button"
							@click="modlexIconColor = ''"
							>{{
								formatMessage({ id: 'app.modlex.settings.reset', defaultMessage: 'Reset' })
							}}</Button
						>
					</div>
				</div>

				<div
					class="setting-row"
					:class="{ 'modlex-locked': modlexAutoThemeFromWallpaper }"
					:inert="modlexAutoThemeFromWallpaper"
				>
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({
									id: 'app.modlex.settings.dividers-and-edges',
									defaultMessage: 'Dividers and edges',
								})
							}}
						</h3>
						<p class="setting-row__desc">
							{{ modlexDividerColor || formatMessage(notices.defaultColor) }}
						</p>
					</div>
					<div class="flex items-center gap-2">
						<input
							type="color"
							class="color-picker"
							:value="modlexDividerColor || DEFAULT_DIVIDER"
							@input="modlexDividerColor = ($event.target as HTMLInputElement).value"
						/>
						<Button
							v-if="modlexDividerColor"
							type="outlined"
							size="sm"
							native-type="button"
							@click="modlexDividerColor = ''"
							>{{
								formatMessage({ id: 'app.modlex.settings.reset', defaultMessage: 'Reset' })
							}}</Button
						>
					</div>
				</div>

				<div class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({
									id: 'app.modlex.settings.double-border',
									defaultMessage: 'Double border',
								})
							}}
						</h3>
						<p class="setting-row__desc">
							{{
								formatMessage({
									id: 'app.modlex.settings.add-inner-and-outer-outlines-over-edges-and-dividers',
									defaultMessage: 'Add inner and outer outlines over edges and dividers.',
								})
							}}
						</p>
					</div>
					<Toggle v-model="modlexDoubleBorderEnabled" />
				</div>

				<div v-if="modlexDoubleBorderEnabled" class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({
									id: 'app.modlex.settings.border-colors',
									defaultMessage: 'Border colors',
								})
							}}
						</h3>
						<p class="setting-row__desc">
							{{
								formatMessage({
									id: 'app.modlex.settings.inner-and-outer-outlines',
									defaultMessage: 'Inner and outer outlines.',
								})
							}}
						</p>
					</div>
					<div class="flex items-center gap-2">
						<input
							v-model="modlexDoubleBorderInner"
							v-tooltip="'Внутренняя линия'"
							type="color"
							class="color-picker"
						/>
						<input
							v-model="modlexDoubleBorderOuter"
							v-tooltip="'Внешняя линия'"
							type="color"
							class="color-picker"
						/>
					</div>
				</div>

				<div class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({
									id: 'app.modlex.settings.theme-code',
									defaultMessage: 'Theme code',
								})
							}}
						</h3>
						<p class="setting-row__desc">
							{{
								formatMessage({
									id: 'app.modlex.settings.save-or-import-all-theme-colors-using-one-code',
									defaultMessage: 'Save or import all theme colors using one code.',
								})
							}}
						</p>
					</div>
					<Button type="outlined" size="sm" native-type="button" @click="copyThemeCode">{{
						formatMessage({ id: 'app.modlex.settings.copy-code', defaultMessage: 'Copy code' })
					}}</Button>
				</div>

				<div class="setting-row">
					<input
						v-model="importThemeCodeInput"
						type="text"
						class="console-text-input flex-1"
						:placeholder="
							formatMessage({
								id: 'app.modlex.settings.paste-a-theme-code-here',
								defaultMessage: 'Paste a theme code here',
							})
						"
						autocomplete="off"
						spellcheck="false"
					/>
					<Button type="outlined" size="sm" native-type="button" @click="applyThemeCodeInput">{{
						formatMessage({ id: 'app.modlex.settings.apply', defaultMessage: 'Apply' })
					}}</Button>
				</div>
			</div>
		</div>

		<!-- Главная страница -->
		<div
			class="settings-section"
			data-settings-anchor="home"
			data-settings-keywords="главная главный экран домашняя страница jump in недавние последние библиотека карточки размер маленькие крупные компактные поиск фильтры скрыть инстанс сборки сборка код раскладки"
			data-settings-label="Главная страница"
		>
			<h2 class="settings-section__title">
				{{ formatMessage({ id: 'app.modlex.settings.home-page', defaultMessage: 'Home page' }) }}
			</h2>
			<p class="settings-section__desc">
				{{
					formatMessage({
						id: 'app.modlex.settings.choose-which-sections-to-show-and-their-sizes-right-click-an-instance-to-hide-it-from',
						defaultMessage:
							'Choose which sections to show and their sizes. Right-click an instance to hide it from Home.',
					})
				}}
			</p>
			<div v-if="modlexWallpaperLayoutHint" class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.wallpaper-layout',
								defaultMessage: 'Wallpaper layout',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.this-wallpaper-provides-a-home-layout',
								defaultMessage: 'This wallpaper provides a Home layout.',
							})
						}}
					</p>
				</div>
				<Toggle v-model="modlexUseWallpaperLayout" />
			</div>
			<div
				class="setting-row"
				:class="{ 'modlex-locked': modlexWallpaperLayoutActive }"
				:inert="modlexWallpaperLayoutActive"
			>
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.jump-in-section',
								defaultMessage: 'Jump in section',
							})
						}}
					</h3>
				</div>
				<Toggle
					:model-value="modlexHomeShowJumpIn && appSettings.showJumpIn"
					@update:model-value="setJumpInVisible"
				/>
			</div>
			<div
				v-if="modlexHomeShowJumpIn"
				class="setting-row"
				:class="{ 'modlex-locked': modlexWallpaperLayoutActive }"
				:inert="modlexWallpaperLayoutActive"
			>
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.jump-in-row-size',
								defaultMessage: 'Jump in row size',
							})
						}}
					</h3>
				</div>
				<select v-model="modlexHomeJumpInSize" class="console-text-input">
					<option value="normal">
						{{ formatMessage({ id: 'app.modlex.settings.normal', defaultMessage: 'Normal' }) }}
					</option>
					<option value="compact">
						{{ formatMessage({ id: 'app.modlex.settings.compact', defaultMessage: 'Compact' }) }}
					</option>
				</select>
			</div>
			<div
				class="setting-row"
				:class="{ 'modlex-locked': modlexWallpaperLayoutActive }"
				:inert="modlexWallpaperLayoutActive"
			>
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.library-section',
								defaultMessage: 'Library section',
							})
						}}
					</h3>
				</div>
				<Toggle v-model="modlexHomeShowLibrary" />
			</div>
			<div
				v-if="modlexHomeShowLibrary"
				class="setting-row"
				:class="{ 'modlex-locked': modlexWallpaperLayoutActive }"
				:inert="modlexWallpaperLayoutActive"
			>
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.library-search-and-filters',
								defaultMessage: 'Library search and filters',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.also-hides-the-new-group-and-new-instance-buttons-use-the-button-or-right-click-the-b',
								defaultMessage:
									'Also hides the New group and New instance buttons. Use the + button or right-click the background to create an instance.',
							})
						}}
					</p>
				</div>
				<Toggle v-model="modlexHomeShowLibrarySearch" />
			</div>
			<div
				v-if="modlexHomeShowLibrary"
				class="setting-row"
				:class="{ 'modlex-locked': modlexWallpaperLayoutActive }"
				:inert="modlexWallpaperLayoutActive"
			>
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.library-card-size',
								defaultMessage: 'Library card size',
							})
						}}
					</h3>
				</div>
				<select v-model="modlexHomeCardSize" class="console-text-input">
					<option value="small">
						{{ formatMessage({ id: 'app.modlex.settings.small', defaultMessage: 'Small' }) }}
					</option>
					<option value="medium">
						{{ formatMessage({ id: 'app.modlex.settings.medium', defaultMessage: 'Medium' }) }}
					</option>
					<option value="large">
						{{ formatMessage({ id: 'app.modlex.settings.large', defaultMessage: 'Large' }) }}
					</option>
				</select>
			</div>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.layout-code',
								defaultMessage: 'Layout code',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.export-section-sizes-and-visibility-as-a-shareable-code',
								defaultMessage: 'Export section sizes and visibility as a shareable code.',
							})
						}}
					</p>
				</div>
				<Button type="outlined" size="sm" native-type="button" @click="copyLayoutCode">{{
					formatMessage({ id: 'app.modlex.settings.copy-code', defaultMessage: 'Copy code' })
				}}</Button>
			</div>
			<div class="setting-row">
				<input
					v-model="importLayoutCodeInput"
					type="text"
					class="console-text-input flex-1"
					:placeholder="
						formatMessage({
							id: 'app.modlex.settings.paste-a-layout-code-here',
							defaultMessage: 'Paste a layout code here',
						})
					"
					autocomplete="off"
					spellcheck="false"
				/>
				<Button type="outlined" size="sm" native-type="button" @click="applyLayoutCodeInput">{{
					formatMessage({ id: 'app.modlex.settings.apply', defaultMessage: 'Apply' })
				}}</Button>
			</div>
		</div>

		<!-- Фон лаунчера -->
		<div
			class="settings-section"
			data-settings-anchor="background"
			data-settings-keywords="фон обои wallpaper видео гиф gif картинка изображение html анимация размытие блюр прозрачность живые обои заставка"
			data-settings-label="Фон"
		>
			<h2 class="settings-section__title">
				{{
					formatMessage({
						id: 'app.modlex.settings.launcher-background',
						defaultMessage: 'Launcher background',
					})
				}}
			</h2>
			<p class="settings-section__desc">
				{{
					formatMessage({
						id: 'app.modlex.settings.use-an-image-gif-video-or-interactive-html-wallpaper-as-the-launcher-background',
						defaultMessage:
							'Use an image, GIF, video or interactive HTML wallpaper as the launcher background.',
					})
				}}
			</p>

			<div v-if="globalBackgroundPreviewUrl" class="bg-preview">
				<div
					v-if="globalBackgroundIsHtml"
					class="bg-preview__media flex items-center justify-center text-sm text-secondary"
				>
					{{
						formatMessage({
							id: 'app.modlex.settings.html-wallpaper-preview-is-available-on-home',
							defaultMessage: 'HTML wallpaper preview is available on Home',
						})
					}}
				</div>
				<video
					v-else-if="globalBackgroundIsVideo"
					ref="bgPreviewVideo"
					:src="`${globalBackgroundPreviewUrl}#t=0.1`"
					preload="metadata"
					muted
					playsinline
					class="bg-preview__media"
					@loadedmetadata="onPreviewMeta"
				/>
				<GifCanvas
					v-else-if="globalBackgroundIsGif && gifTimelineSupported"
					:url="globalBackgroundPreviewUrl"
					:playing="false"
					:still-at="gifPreviewAt"
					:max-size="640"
					class="bg-preview__media"
					@failed="gifPreviewFailed = true"
				/>
				<img v-else :src="globalBackgroundPreviewUrl" alt="" class="bg-preview__media" />
			</div>

			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.background-file',
								defaultMessage: 'Background file',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.image-gif-video-mp4-webm-or-a-self-contained-html-file',
								defaultMessage: 'Image, GIF, video (mp4/webm) or a self-contained HTML file.',
							})
						}}
					</p>
				</div>
				<div class="flex items-center gap-2">
					<Button
						type="outlined"
						size="sm"
						native-type="button"
						:disabled="pickingBackground"
						@click="pickGlobalBackground"
					>
						{{ globalBackgroundPreviewUrl ? 'Заменить' : 'Выбрать файл' }}
					</Button>
					<Button
						v-if="globalBackgroundPreviewUrl"
						type="outlined"
						size="sm"
						native-type="button"
						@click="removeGlobalBackground"
						>{{
							formatMessage({ id: 'app.modlex.settings.remove', defaultMessage: 'Remove' })
						}}</Button
					>
				</div>
			</div>
			<p v-if="backgroundSizeWarning" class="platform-warning">⚠ {{ backgroundSizeWarning }}</p>

			<template v-if="globalBackgroundPreviewUrl">
				<div class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{ formatMessage({ id: 'app.modlex.settings.opacity', defaultMessage: 'Opacity' }) }}
						</h3>
					</div>
					<div class="modlex-slider">
						<Slider
							:model-value="Math.round(modlexGlobalBackgroundOpacity * 100)"
							:min="0"
							:max="100"
							:step="5"
							unit="%"
							@update:model-value="onOpacityChange"
						/>
					</div>
				</div>
				<div class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{ formatMessage({ id: 'app.modlex.settings.blur', defaultMessage: 'Blur' }) }}
						</h3>
					</div>
					<div class="modlex-slider">
						<Slider
							:model-value="modlexGlobalBackgroundBlurPx"
							:min="0"
							:max="30"
							:step="1"
							unit="px"
							@update:model-value="onBlurChange"
						/>
					</div>
				</div>
				<div v-if="globalBackgroundIsAnimated" class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({ id: 'app.modlex.settings.animation', defaultMessage: 'Animation' })
							}}
						</h3>
						<p class="setting-row__desc">
							{{
								formatMessage({
									id: 'app.modlex.settings.disable-animation-to-reduce-load-on-slower-devices',
									defaultMessage: 'Disable animation to reduce load on slower devices.',
								})
							}}
						</p>
					</div>
					<Toggle
						:model-value="modlexGlobalBackgroundAnimated"
						@update:model-value="onAnimatedToggle"
					/>
				</div>
				<div v-if="globalBackgroundIsVideo || globalBackgroundIsHtml" class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">
							{{
								formatMessage({
									id: 'app.modlex.settings.wallpaper-audio',
									defaultMessage: 'Wallpaper audio',
								})
							}}
						</h3>
						<p class="setting-row__desc">
							{{
								formatMessage({
									id: 'app.modlex.settings.pause-playback-when-the-launcher-window-is-inactive',
									defaultMessage: 'Pause playback when the launcher window is inactive.',
								})
							}}
						</p>
					</div>
					<div class="modlex-slider">
						<Slider
							:model-value="Math.round(modlexGlobalBackgroundVolume * 100)"
							:min="0"
							:max="100"
							:step="1"
							unit="%"
							@update:model-value="onBackgroundVolume"
						/>
					</div>
				</div>
				<template
					v-if="
						(globalBackgroundIsVideo || (globalBackgroundIsGif && gifTimelineSupported)) &&
						bgDurationSec > 0
					"
				>
					<div
						class="setting-row"
						:class="{ 'modlex-locked': !modlexGlobalBackgroundAnimated }"
						:inert="!modlexGlobalBackgroundAnimated"
					>
						<div class="setting-row__info">
							<h3 class="setting-row__label">
								{{
									formatMessage({
										id: 'app.modlex.settings.video-start',
										defaultMessage: 'Video start',
									})
								}}
							</h3>
							<p class="setting-row__desc">
								{{
									formatMessage({
										id: 'app.modlex.settings.loop-only-the-selected-part-of-the-wallpaper',
										defaultMessage: 'Loop only the selected part of the wallpaper.',
									})
								}}
							</p>
						</div>
						<div class="modlex-slider">
							<Slider
								:model-value="trimStartSec"
								:disabled="!modlexGlobalBackgroundAnimated"
								:min="0"
								:max="bgDurationSec"
								:step="0.1"
								:unit="formatMessage({ id: 'app.modlex.settings.s', defaultMessage: 's' })"
								@update:model-value="onTrimStart"
							/>
						</div>
					</div>
					<div
						class="setting-row"
						:class="{ 'modlex-locked': !modlexGlobalBackgroundAnimated }"
						:inert="!modlexGlobalBackgroundAnimated"
					>
						<div class="setting-row__info">
							<h3 class="setting-row__label">
								{{
									formatMessage({
										id: 'app.modlex.settings.video-end',
										defaultMessage: 'Video end',
									})
								}}
							</h3>
						</div>
						<div class="modlex-slider">
							<Slider
								:model-value="trimEndSec"
								:disabled="!modlexGlobalBackgroundAnimated"
								:min="0"
								:max="bgDurationSec"
								:step="0.1"
								:unit="formatMessage({ id: 'app.modlex.settings.s', defaultMessage: 's' })"
								@update:model-value="onTrimEnd"
							/>
						</div>
					</div>
					<div
						class="setting-row"
						:class="{ 'modlex-locked': modlexGlobalBackgroundAnimated }"
						:inert="modlexGlobalBackgroundAnimated"
					>
						<div class="setting-row__info">
							<h3 class="setting-row__label">
								{{
									formatMessage({
										id: 'app.modlex.settings.paused-frame',
										defaultMessage: 'Paused frame',
									})
								}}
							</h3>
							<p class="setting-row__desc">
								{{
									formatMessage({
										id: 'app.modlex.settings.show-this-frame-when-animation-is-disabled',
										defaultMessage: 'Show this frame when animation is disabled.',
									})
								}}
							</p>
						</div>
						<div class="modlex-slider">
							<Slider
								:model-value="freezeSec"
								:disabled="modlexGlobalBackgroundAnimated"
								:min="0"
								:max="bgDurationSec"
								:step="0.1"
								:unit="formatMessage({ id: 'app.modlex.settings.s', defaultMessage: 's' })"
								@update:model-value="onFreeze"
							/>
						</div>
					</div>
				</template>
			</template>
		</div>

		<!-- Консоль запуска -->
		<div
			class="settings-section"
			data-settings-anchor="console"
			data-settings-keywords="консоль запуска лог логи журнал матрица дождь надпись текст цвет символы"
			data-settings-label="Консоль"
		>
			<h2 class="settings-section__title">
				{{
					formatMessage({
						id: 'app.modlex.settings.launch-console',
						defaultMessage: 'Launch console',
					})
				}}
			</h2>
			<p class="settings-section__desc">
				{{
					formatMessage({
						id: 'app.modlex.settings.customize-the-text-and-its-size-in-the-console-when-no-game-is-running',
						defaultMessage:
							'Customize the text and its size in the console when no game is running.',
					})
				}}
			</p>
			<!-- ===== MODLEX: превью и ползунки размера/зазора временно отключены,
			<div class="console-preview">
				<BaseTerminal
					ref="previewTerminal"
					empty-state-type="instance"
					:empty-state-text="modlexConsoleText || undefined"
					:empty-state-scale="modlexConsoleScale || undefined"
					:empty-state-letter-gap="modlexConsoleLetterGap"
					:empty-state-fill-char="modlexConsoleFillChar || undefined"
					:empty-state-rain-chars="modlexConsoleRainChars || undefined"
					@ready="previewTerminal?.writeEmptyState()"
				/>
			</div>
			-->
			<div class="console-settings-controls">
				<label class="console-field">
					<span class="console-field__label">{{
						formatMessage({ id: 'app.modlex.settings.text', defaultMessage: 'Text' })
					}}</span>
					<input
						v-model="modlexConsoleText"
						type="text"
						maxlength="20"
						placeholder="NO SIGNAL"
						class="console-text-input"
						autocomplete="off"
						autocorrect="off"
						spellcheck="false"
						data-1p-ignore
						data-lpignore="true"
					/>
				</label>
				<!--
				<label class="console-field">
					<span class="console-field__label">
						Размер {{ modlexConsoleScale > 0 ? `(${modlexConsoleScale})` : '(авто)' }}
					</span>
					<input v-model.number="modlexConsoleScale" type="range" min="0" max="6" step="1" />
				</label>
				<label class="console-field">
					<span class="console-field__label"
						>Зазор между буквами ({{ modlexConsoleLetterGap }})</span
					>
					<input v-model.number="modlexConsoleLetterGap" type="range" min="0" max="6" step="1" />
				</label>
				-->
				<label class="console-field">
					<span class="console-field__label">{{
						formatMessage({
							id: 'app.modlex.settings.letter-fill-character',
							defaultMessage: 'Letter fill character',
						})
					}}</span>
					<input
						v-model="modlexConsoleFillChar"
						type="text"
						maxlength="1"
						placeholder="#"
						class="console-text-input console-text-input--narrow"
						autocomplete="off"
						spellcheck="false"
					/>
				</label>
				<label class="console-field">
					<span class="console-field__label">{{
						formatMessage({
							id: 'app.modlex.settings.rain-characters',
							defaultMessage: 'Rain characters',
						})
					}}</span>
					<input
						v-model="modlexConsoleRainChars"
						type="text"
						placeholder="ｦｱｳｴｵｶｷｹｺｻｼｽｾｿﾀﾂﾃﾅﾆﾇﾈﾊﾋﾎﾏﾐﾑﾒﾓﾔﾕﾗﾘﾜ0123456789"
						class="console-text-input"
						autocomplete="off"
						spellcheck="false"
					/>
				</label>
			</div>

			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.matrix-rain-animation',
								defaultMessage: 'Matrix rain animation',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.show-animated-rain-while-no-game-is-running-when-disabled-a-wolf-is-shown-instead',
								defaultMessage:
									'Show animated rain while no game is running. When disabled, a wolf is shown instead.',
							})
						}}
					</p>
				</div>
				<Toggle v-model="modlexConsoleRainEnabled" />
			</div>

			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.letter-fill-color',
								defaultMessage: 'Letter fill color',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.only-applies-to-letters-in-matrix-rain',
								defaultMessage: 'Only applies to letters in matrix rain:',
							})
						}}{{ modlexConsoleFillColor ? modlexConsoleFillColor : 'стандартный (серый)' }}
					</p>
				</div>
				<div class="flex items-center gap-2">
					<input
						type="color"
						class="color-picker"
						:value="modlexConsoleFillColor || DEFAULT_CONSOLE_FILL"
						@input="modlexConsoleFillColor = ($event.target as HTMLInputElement).value"
					/>
					<Button
						v-if="modlexConsoleFillColor"
						type="outlined"
						size="sm"
						native-type="button"
						@click="modlexConsoleFillColor = ''"
						>{{
							formatMessage({ id: 'app.modlex.settings.reset', defaultMessage: 'Reset' })
						}}</Button
					>
				</div>
			</div>

			<div v-if="modlexConsoleRainEnabled" class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.rain-character-color',
								defaultMessage: 'Rain character color',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{ modlexConsoleRainColor ? modlexConsoleRainColor : 'стандартный (зелёный)' }}
					</p>
				</div>
				<div class="flex items-center gap-2">
					<input
						type="color"
						class="color-picker"
						:value="modlexConsoleRainColor || DEFAULT_CONSOLE_RAIN"
						@input="modlexConsoleRainColor = ($event.target as HTMLInputElement).value"
					/>
					<Button
						v-if="modlexConsoleRainColor"
						type="outlined"
						size="sm"
						native-type="button"
						@click="modlexConsoleRainColor = ''"
						>{{
							formatMessage({ id: 'app.modlex.settings.reset', defaultMessage: 'Reset' })
						}}</Button
					>
				</div>
			</div>

			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.console-background',
								defaultMessage: 'Console background',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.a-separate-color-from-the-launcher-background',
								defaultMessage: 'A separate color from the launcher background:',
							})
						}}{{ modlexConsoleBgColor ? modlexConsoleBgColor : 'стандартный цвет темы' }}
					</p>
				</div>
				<div class="flex items-center gap-2">
					<input
						type="color"
						class="color-picker"
						:value="modlexConsoleBgColor || DEFAULT_CONSOLE_BG"
						@input="modlexConsoleBgColor = ($event.target as HTMLInputElement).value"
					/>
					<Button
						v-if="modlexConsoleBgColor"
						type="outlined"
						size="sm"
						native-type="button"
						@click="modlexConsoleBgColor = ''"
						>{{
							formatMessage({ id: 'app.modlex.settings.reset', defaultMessage: 'Reset' })
						}}</Button
					>
				</div>
			</div>

			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.reset-console-settings',
								defaultMessage: 'Reset console settings',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.restore-the-default-console-text-characters-and-colors',
								defaultMessage: 'Restore the default console text, characters and colors.',
							})
						}}
					</p>
				</div>
				<Button type="outlined" size="sm" native-type="button" @click="resetConsoleSettings">{{
					formatMessage({ id: 'app.modlex.settings.reset-all', defaultMessage: 'Reset all' })
				}}</Button>
			</div>
		</div>

		<!-- Discord -->
		<div
			class="settings-section"
			data-settings-anchor="discord"
			data-settings-keywords="дискорд discord rpc присутствие статус активность игра"
			data-settings-label="Discord"
		>
			<h2 class="settings-section__title">Discord Rich Presence</h2>
			<p class="settings-section__desc">
				{{
					formatMessage({
						id: 'app.modlex.settings.custom-status-instead-of-playing',
						defaultMessage: 'Custom status instead of “Playing',
					})
				}}{{ '{instance}'
				}}{{
					formatMessage({
						id: 'app.modlex.settings.when-discord-rich-presence-is-enabled-in-settings-account-privacy',
						defaultMessage:
							'” when Discord Rich Presence is enabled in Settings → Account → Privacy.',
					})
				}}
			</p>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.status-text',
								defaultMessage: 'Status text',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{ '{instance}'
						}}{{
							formatMessage({
								id: 'app.modlex.settings.inserts-the-name-of-the-running-instance',
								defaultMessage: 'inserts the name of the running instance',
							})
						}}
					</p>
				</div>
				<input
					:value="discordMessage"
					type="text"
					maxlength="128"
					:placeholder="
						formatMessage({
							id: 'app.modlex.settings.playing-instance',
							defaultMessage: 'Playing {instance}',
						})
					"
					class="console-text-input"
					autocomplete="off"
					spellcheck="false"
					@input="onDiscordMessageInput(($event.target as HTMLInputElement).value)"
				/>
			</div>

			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({ id: 'app.modlex.settings.idle-text', defaultMessage: 'Idle text' })
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.shown-when-no-instance-is-running',
								defaultMessage: 'Shown when no instance is running.',
							})
						}}
					</p>
				</div>
				<input
					:value="discordIdleMessage"
					type="text"
					maxlength="128"
					:placeholder="formatMessage({ id: 'app.modlex.settings.idle', defaultMessage: 'Idle…' })"
					class="console-text-input"
					autocomplete="off"
					spellcheck="false"
					@input="onDiscordIdleMessageInput(($event.target as HTMLInputElement).value)"
				/>
			</div>
		</div>

		<!-- Запуск -->
		<div
			v-if="multiLaunchFeatureEnabled"
			class="settings-section"
			data-settings-anchor="launch"
			data-settings-keywords="запуск мультизапуск несколько аккаунтов одновременно мульти"
			data-settings-label="Запуск"
		>
			<h2 class="settings-section__title">
				{{ formatMessage({ id: 'app.modlex.settings.launching', defaultMessage: 'Launching' }) }}
			</h2>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.disable-multiple-account-launch',
								defaultMessage: 'Disable multiple-account launch',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.remove-the-multiple-account-launch-button-from-instance-pages',
								defaultMessage: 'Remove the multiple-account launch button from instance pages.',
							})
						}}
					</p>
				</div>
				<Toggle v-model="modlexHideMultiLaunch" />
			</div>
		</div>

		<!-- Уведомления -->
		<div
			class="settings-section"
			data-settings-anchor="notifications"
			data-settings-keywords="уведомления предупреждения подсказки mojang моджанг серверы недоступны авторизация майнкрафт закрыть скрыть чек-лист начало работы мультиплеер"
			data-settings-label="Уведомления"
		>
			<h2 class="settings-section__title">
				{{
					formatMessage({
						id: 'app.modlex.settings.notifications',
						defaultMessage: 'Notifications',
					})
				}}
			</h2>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.warn-when-mojang-servers-are-unreachable',
								defaultMessage: 'Warn when Mojang servers are unreachable',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.show-a-warning-when-mojang-authentication-servers-are-not-responding',
								defaultMessage:
									'Show a warning when Mojang authentication servers are not responding.',
							})
						}}
					</p>
				</div>
				<Toggle v-model="modlexNotifyAuthUnreachable" />
			</div>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.dismissed-hints',
								defaultMessage: 'Dismissed hints',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.restore-dismissed-hints-including-onboarding-and-the-minecraft-1-16-5-multiplayer-war',
								defaultMessage:
									'Restore dismissed hints, including onboarding and the Minecraft 1.16.5 multiplayer warning.',
							})
						}}
					</p>
				</div>
				<Button type="outlined" size="sm" native-type="button" @click="resetDismissedHints">{{
					formatMessage({ id: 'app.modlex.settings.show-again', defaultMessage: 'Show again' })
				}}</Button>
			</div>
		</div>

		<!-- Обновления -->
		<div
			class="settings-section"
			data-settings-anchor="updates"
			data-settings-keywords="обновления обновить версия бета канал релиз апдейт update"
			data-settings-label="Обновления"
		>
			<h2 class="settings-section__title">
				{{ formatMessage({ id: 'app.modlex.settings.updates', defaultMessage: 'Updates' }) }}
			</h2>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.update-channel',
								defaultMessage: 'Update channel',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							updateChannel === 'beta'
								? 'Сейчас вы на бета-канале — получаете тестовые версии раньше остальных.'
								: 'Публичный канал — стабильные версии.'
						}}
					</p>
				</div>
				<div
					v-if="updateChannel === 'stable'"
					class="toggle-lock-wrapper"
					:class="{ 'toggle-lock-wrapper--locked': switchToBetaLocked }"
				>
					<Button type="colored" color="brand" native-type="button" @click="onSwitchToBetaClick">{{
						formatMessage({
							id: 'app.modlex.settings.enable-beta-channel',
							defaultMessage: 'Enable beta channel',
						})
					}}</Button>
				</div>
				<div
					v-else
					class="toggle-lock-wrapper"
					:class="{ 'toggle-lock-wrapper--locked': switchToStableLocked }"
				>
					<Button
						type="outlined"
						native-type="button"
						:disabled="switchingChannel"
						@click="onSwitchToStableClick"
						>{{
							formatMessage({
								id: 'app.modlex.settings.return-to-public-channel',
								defaultMessage: 'Return to public channel',
							})
						}}</Button
					>
				</div>
			</div>
		</div>

		<!-- Фоновый режим -->
		<div
			class="settings-section"
			data-settings-anchor="background-mode"
			data-settings-keywords="фон фоновый режим трей автозапуск автозагрузка при включении пк закрытие окна автообновление фоновое обновление"
			data-settings-label="Фоновый режим"
		>
			<h2 class="settings-section__title">{{ formatMessage(messages.backgroundMode) }}</h2>
			<p class="settings-section__desc">
				{{ formatMessage(messages.backgroundModeDescription) }}
			</p>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">{{ formatMessage(messages.backgroundEnabled) }}</h3>
					<p class="setting-row__desc">
						{{ formatMessage(messages.backgroundEnabledDescription) }}
					</p>
				</div>
				<Toggle
					:model-value="modlexBackgroundEnabled"
					@update:model-value="setBackgroundSetting('modlex_background_enabled', $event)"
				/>
			</div>
			<template v-if="modlexBackgroundEnabled">
				<div class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">{{ formatMessage(messages.autostartEnabled) }}</h3>
						<p class="setting-row__desc">
							{{ formatMessage(messages.autostartEnabledDescription) }}
						</p>
					</div>
					<Toggle
						:model-value="modlexAutostartEnabled"
						@update:model-value="setBackgroundSetting('modlex_autostart_enabled', $event)"
					/>
				</div>
				<div class="setting-row">
					<div class="setting-row__info">
						<h3 class="setting-row__label">{{ formatMessage(messages.backgroundAutoUpdate) }}</h3>
						<p class="setting-row__desc">
							{{ formatMessage(messages.backgroundAutoUpdateDescription) }}
						</p>
					</div>
					<Toggle
						:model-value="modlexBackgroundAutoUpdate"
						@update:model-value="setBackgroundSetting('modlex_background_auto_update', $event)"
					/>
				</div>
			</template>
		</div>

		<BetaChannelModal ref="betaModal" @approved="onBetaApproved" />

		<!-- Контент -->
		<div
			class="settings-section"
			data-settings-anchor="content"
			data-settings-keywords="контент моды ресурспаки шейдеры установка пакеты новости источник новостей news github modrinth выключить"
			data-settings-label="Контент и новости"
		>
			<h2 class="settings-section__title">
				{{
					formatMessage({
						id: 'app.modlex.settings.content-and-news',
						defaultMessage: 'Content and news',
					})
				}}
			</h2>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.news-source',
								defaultMessage: 'News source',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.choose-where-the-sidebar-loads-news-from',
								defaultMessage: 'Choose where the sidebar loads news from.',
							})
						}}
					</p>
				</div>
				<DropdownSelect
					v-model="modlexNewsSource"
					name="news-source"
					:options="newsSourceOptions"
					:display-name="getNewsLabel"
					class="settings-dropdown"
				/>
			</div>
		</div>

		<!-- Оформление инстансов -->
		<div
			class="settings-section"
			data-settings-anchor="instance-look"
			data-settings-keywords="оформление инстанс инстансов сборки сборка автор авторов хедер карточка баннер логотип анимации анимация картинка статика"
			data-settings-label="Оформление инстансов"
		>
			<h2 class="settings-section__title">
				{{
					formatMessage({
						id: 'app.modlex.settings.instance-customization',
						defaultMessage: 'Instance customization',
					})
				}}
			</h2>
			<p class="settings-section__desc">
				{{
					formatMessage({
						id: 'app.modlex.settings.modpack-authors-can-provide-a-custom-header-card-banner-and-logo',
						defaultMessage: 'Modpack authors can provide a custom header, card, banner and logo.',
					})
				}}
			</p>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.customization-from-modpack-authors',
								defaultMessage: 'Customization from modpack authors',
							})
						}}
					</h3>
				</div>
				<DropdownSelect
					v-model="modlexInstanceCustomizationMode"
					name="instance-customization-mode"
					:options="instanceCustomizationModes"
					:display-name="getCustomizationModeLabel"
					class="settings-dropdown"
				/>
			</div>
			<div
				class="setting-row"
				:class="{ 'modlex-locked': modlexInstanceCustomizationMode !== 'all' }"
				:inert="modlexInstanceCustomizationMode !== 'all'"
			>
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.customization-animations',
								defaultMessage: 'Customization animations',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.disable-if-cards-or-pages-feel-slow',
								defaultMessage: 'Disable if cards or pages feel slow.',
							})
						}}
					</p>
				</div>
				<Toggle v-model="modlexInstanceAnimations" />
			</div>
		</div>

		<!-- Платформы поиска -->
		<div
			class="settings-section"
			data-settings-anchor="platforms"
			data-settings-keywords="платформы поиск модов curseforge курсфордж modrinth модринт источники каталог"
			data-settings-label="Платформы"
		>
			<h2 class="settings-section__title">
				{{ formatMessage({ id: 'app.modlex.settings.platforms', defaultMessage: 'Platforms' }) }}
			</h2>
			<p class="settings-section__desc">
				{{
					formatMessage({
						id: 'app.modlex.settings.choose-sources-for-finding-and-installing-mods-at-least-one-platform-must-remain-enab',
						defaultMessage:
							'Choose sources for finding and installing mods. At least one platform must remain enabled.',
					})
				}}
			</p>

			<!-- Modrinth -->
			<div class="setting-row platform-row">
				<div class="platform-logo modrinth-logo">
					<img src="https://cdn.modrinth.com/modrinth-new.png" alt="Modrinth" />
				</div>
				<div class="setting-row__info">
					<h3 class="setting-row__label">Modrinth</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.the-official-modrinth-mod-catalog',
								defaultMessage: 'The official Modrinth mod catalog.',
							})
						}}
					</p>
				</div>
				<Toggle :model-value="modlexEnableModrinth" @update:model-value="onToggleModrinth" />
			</div>

			<!-- CurseForge -->
			<div class="setting-row platform-row">
				<div class="platform-logo cf-logo">
					<svg viewBox="0 0 32 32" fill="none" xmlns="http://www.w3.org/2000/svg">
						<path d="M8 6h10l-3 7h5L9 28l3-11H7L8 6z" fill="#F16436" />
					</svg>
				</div>
				<div class="setting-row__info">
					<h3 class="setting-row__label">CurseForge</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.a-large-catalog-of-minecraft-mods',
								defaultMessage: 'A large catalog of Minecraft mods.',
							})
						}}
					</p>
				</div>
				<div class="toggle-lock-wrapper" :class="{ 'toggle-lock-wrapper--locked': cfLocked }">
					<Toggle :model-value="cfDisplayValue" @update:model-value="onToggleCurseForge" />
				</div>
			</div>

			<p v-if="!modlexEnableModrinth && !cfDisplayValue" class="platform-warning">
				{{
					formatMessage({
						id: 'app.modlex.settings.enable-at-least-one-platform',
						defaultMessage: '⚠ Enable at least one platform.',
					})
				}}
			</p>
		</div>

		<!-- Для опытных — всегда в самом конце -->
		<div
			class="settings-section"
			data-settings-anchor="experienced"
			data-settings-keywords="для опытных опытные экспертные эксперимент риск хостс hosts мультиплеер офлайн"
			data-settings-label="Для опытных"
		>
			<h2 class="settings-section__title">
				{{
					formatMessage({
						id: 'app.modlex.settings.advanced-users',
						defaultMessage: 'Advanced users',
					})
				}}
			</h2>
			<div class="setting-row">
				<div class="setting-row__info">
					<h3 class="setting-row__label">
						{{
							formatMessage({
								id: 'app.modlex.settings.show-advanced-users-tab',
								defaultMessage: 'Show Advanced users tab',
							})
						}}
					</h3>
					<p class="setting-row__desc">
						{{
							formatMessage({
								id: 'app.modlex.settings.open-settings-that-require-understanding-the-consequences-such-as-the-hosts-file-mult',
								defaultMessage:
									'Open settings that require understanding the consequences, such as the hosts-file multiplayer workaround. Requires explicit confirmation.',
							})
						}}
					</p>
				</div>
				<Toggle
					:model-value="modlexExperiencedModeUnlocked"
					@update:model-value="onExperiencedToggle"
				/>
			</div>
		</div>

		<ExperiencedModeUnlockModal ref="unlockModal" />
	</div>
</template>

<script setup lang="ts">
import { SearchIcon, XIcon } from '@modrinth/assets'
import { Button, defineMessages, DropdownSelect, Slider, Toggle, useVIntl } from '@modrinth/ui'
import { convertFileSrc } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { stat } from '@tauri-apps/plugin-fs'
import { computed, onBeforeUnmount, onMounted, onUpdated, ref, watch } from 'vue'

import GifCanvas from '@/components/ui/GifCanvas.vue'
import BetaChannelModal from '@/components/ui/modal/BetaChannelModal.vue'
import { useAppSettings } from '@/composables/use-app-settings'
import ExperiencedModeUnlockModal from '@/features/settings/ExperiencedModeUnlockModal.vue'
import { useFeatureFlag } from '@/helpers/feature-flags'
import { gifDecodingSupported, readGifInfo } from '@/helpers/gif-frames'
import {
	globalBackgroundAnimated as modlexGlobalBackgroundAnimated,
	globalBackgroundBlurPx as modlexGlobalBackgroundBlurPx,
	globalBackgroundFreezeAt,
	globalBackgroundIsAnimated,
	globalBackgroundIsGif,
	globalBackgroundIsHtml,
	globalBackgroundIsVideo,
	globalBackgroundOpacity as modlexGlobalBackgroundOpacity,
	globalBackgroundPath,
	globalBackgroundTrimEnd,
	globalBackgroundTrimStart,
	globalBackgroundVolume as modlexGlobalBackgroundVolume,
	persistBackgroundRange,
	persistBackgroundVolume,
	persistGlobalBackground,
	refreshGlobalBackground,
} from '@/helpers/global-background'
import { resetDismissedHints } from '@/helpers/modlex-dismissed'
import { createSearchMatcher } from '@/helpers/modlex-search'
import {
	exportLayoutCode,
	exportThemeCode,
	importLayoutCode,
	importThemeCode,
	type InstanceCustomizationMode,
	modlexAccentColor,
	modlexAutoAccentFromWallpaper,
	modlexAutoThemeFromWallpaper,
	modlexBgColor,
	modlexClassicSettings,
	modlexConsoleBgColor,
	modlexConsoleFillChar,
	modlexConsoleFillColor,
	modlexConsoleRainChars,
	modlexConsoleRainColor,
	modlexConsoleRainEnabled,
	modlexConsoleText,
	modlexDividerColor,
	modlexDoubleBorderEnabled,
	modlexDoubleBorderInner,
	modlexDoubleBorderOuter,
	modlexEnableCurseForge,
	modlexEnableModrinth,
	modlexExperiencedModeUnlocked,
	modlexFloatingGlassEffect,
	modlexHideAiAgent,
	modlexHideFloatingAccountWidget,
	modlexHideFriends,
	modlexHideMultiLaunch,
	// modlexHideMusicTab,
	modlexHideRightSidebar,
	modlexHideServers,
	modlexHideSyncMenu,
	modlexHomeCardSize,
	modlexHomeJumpInSize,
	modlexHomeShowJumpIn,
	modlexHomeShowLibrary,
	modlexHomeShowLibrarySearch,
	modlexIconColor,
	modlexInstanceAnimations,
	modlexInstanceCustomizationMode,
	modlexNavGlassBlur,
	modlexNavGlassEnabled,
	modlexNavGlassOpacity,
	modlexNewsSource,
	modlexNewYearDecor,
	modlexNewYearForce,
	modlexNewYearSkin,
	modlexNewYearSnow,
	modlexNotifyAuthUnreachable,
	modlexPanelColor,
	modlexSettingsSearchVisible,
	modlexShowWolfLogo,
	modlexTextColor,
	modlexTextOutlineColor,
	modlexTextOutlineEnabled,
	modlexUseWallpaperLayout,
	modlexWallpaperAccent,
	modlexWallpaperLayoutActive,
	modlexWallpaperLayoutHint,
	type NewsSource,
	resetConsoleSettings,
} from '@/helpers/modlex-settings'
import { modlexSettingsMessages as messages } from '@/helpers/modlex-settings-messages'
import {
	newYearActive,
	newYearHolidayPeriod,
	newYearSettingsAvailable,
	resetNewYearGreetingForDev,
} from '@/helpers/new-year'
import {
	get as getSettings,
	modlexCacheGlobalBackground,
	modlexRemoveCachedGlobalBackground,
	set as setSettings,
} from '@/helpers/settings'
import { requestImmediateUpdateCheck } from '@/providers/app-update'

const { formatMessage } = useVIntl()
const notices = defineMessages({
	saveFailed: {
		id: 'app.modlex.save-failed',
		defaultMessage: 'Could not save settings. Please try again.',
	},
	backgroundFilter: { id: 'app.modlex.background-filter', defaultMessage: 'Image / GIF / video' },
	backgroundLarge: {
		id: 'app.modlex.background-large',
		defaultMessage: 'This file is {size} MB and may slow down less powerful devices.',
	},
	backgroundFailed: {
		id: 'app.modlex.background-failed',
		defaultMessage: 'Could not set background',
	},
	all: { id: 'app.modlex.all', defaultMessage: 'All' },
	static: { id: 'app.modlex.static', defaultMessage: 'Static only' },
	off: { id: 'app.modlex.off', defaultMessage: 'Off' },
	themeCopied: { id: 'app.modlex.theme-copied', defaultMessage: 'Theme code copied to clipboard' },
	copyFailed: {
		id: 'app.modlex.copy-failed',
		defaultMessage: 'Could not copy. The code was written to the console.',
	},
	themeApplied: { id: 'app.modlex.theme-applied', defaultMessage: 'Theme applied' },
	themeInvalid: { id: 'app.modlex.theme-invalid', defaultMessage: 'Could not read theme code' },
	layoutCopied: {
		id: 'app.modlex.layout-copied',
		defaultMessage: 'Layout code copied to clipboard',
	},
	layoutApplied: { id: 'app.modlex.layout-applied', defaultMessage: 'Layout applied' },
	layoutInvalid: { id: 'app.modlex.layout-invalid', defaultMessage: 'Could not read layout code' },
	platformRequired: {
		id: 'app.modlex.platform-required',
		defaultMessage: 'At least one platform must remain enabled.',
	},
	curseforgeUnavailable: {
		id: 'app.modlex.curseforge-unavailable',
		defaultMessage:
			'Cannot disable Modrinth: at least one platform must remain enabled, and CurseForge is currently unavailable.',
	},
	defaultColor: { id: 'app.modlex.default-color', defaultMessage: 'Default theme color' },
})

// ===== MODLEX: поиск по вкладке ModLEX =====
// Фильтрует только эту страницу (строки настроек и секции целиком), левый
// список вкладок не трогает. Работает по DOM: разметка секций остаётся как есть.
const rootEl = ref<HTMLElement | null>(null)
const searchQuery = ref('')
const searchEmpty = ref(false)
const appSettings = useAppSettings()
const isDevMode = import.meta.env.DEV

function setNewYearSkin(enabled: boolean) {
	modlexNewYearSkin.value = enabled
	modlexNewYearForce.value = !newYearHolidayPeriod.value && enabled
}

type BackgroundSettingKey =
	| 'modlex_background_enabled'
	| 'modlex_autostart_enabled'
	| 'modlex_background_auto_update'

const modlexBackgroundEnabled = ref(true)
const modlexAutostartEnabled = ref(true)
const modlexBackgroundAutoUpdate = ref(false)

async function setBackgroundSetting(key: BackgroundSettingKey, value: boolean) {
	const target =
		key === 'modlex_background_enabled'
			? modlexBackgroundEnabled
			: key === 'modlex_autostart_enabled'
				? modlexAutostartEnabled
				: modlexBackgroundAutoUpdate
	const previous = target.value
	target.value = value
	try {
		const settings = await getSettings()
		if (key === 'modlex_background_enabled') settings.modlex_background_enabled = value
		else if (key === 'modlex_autostart_enabled') settings.modlex_autostart_enabled = value
		else settings.modlex_background_auto_update = value
		await setSettings(settings)
	} catch {
		target.value = previous
		showInlineNotice(formatMessage(notices.saveFailed))
	}
}

onMounted(async () => {
	try {
		const settings = await getSettings()
		modlexBackgroundEnabled.value = settings.modlex_background_enabled ?? true
		modlexAutostartEnabled.value = settings.modlex_autostart_enabled ?? true
		modlexBackgroundAutoUpdate.value = settings.modlex_background_auto_update ?? false
	} catch {
		// Значения по умолчанию остаются, если настройки ещё недоступны.
	}
})

async function setJumpInVisible(visible: boolean) {
	const previous = modlexHomeShowJumpIn.value
	modlexHomeShowJumpIn.value = visible
	try {
		const settings = await getSettings()
		await setSettings({ ...settings, show_jump_in: visible })
		appSettings.showJumpIn = visible
	} catch {
		modlexHomeShowJumpIn.value = previous
		showInlineNotice(formatMessage(notices.saveFailed))
	}
}

function hideSearch() {
	searchQuery.value = ''
	modlexSettingsSearchVisible.value = false
}

function applySearch() {
	const root = rootEl.value
	if (!root) return
	const query = modlexSettingsSearchVisible.value ? searchQuery.value.trim() : ''
	const matches = createSearchMatcher(query)
	let visibleSections = 0
	root.querySelectorAll<HTMLElement>('.settings-section').forEach((section) => {
		const title = section.querySelector('.settings-section__title')?.textContent ?? ''
		const keywords = section.dataset.settingsKeywords ?? ''
		// попали в название/ключевые слова секции — показываем её целиком
		const sectionHit = !!query && matches(title + ' ' + keywords)
		let anyRow = false
		section.querySelectorAll<HTMLElement>('.setting-row').forEach((row) => {
			const match = !query || sectionHit || matches(row.textContent ?? '')
			row.style.display = match ? '' : 'none'
			if (match) anyRow = true
		})
		const showSection = !query || sectionHit || anyRow
		section.style.display = showSection ? '' : 'none'
		if (showSection) visibleSections++
	})
	searchEmpty.value = !!query && visibleSections === 0
}

watch([searchQuery, modlexSettingsSearchVisible], applySearch)
onUpdated(applySearch)
// ===== END MODLEX =====

// ===== MODLEX: разлок вкладки "Для опытных" =====
const unlockModal = ref<InstanceType<typeof ExperiencedModeUnlockModal>>()

function onExperiencedToggle(value: boolean) {
	if (value) {
		unlockModal.value?.show()
		return
	}
	modlexExperiencedModeUnlocked.value = false
}
// ===== END MODLEX =====

// ===== MODLEX: фон лаунчера =====
const pickingBackground = ref(false)
const backgroundSizeWarning = ref('')
const BACKGROUND_SIZE_WARNING_THRESHOLD_MB = 100

onMounted(refreshGlobalBackground)

const globalBackgroundPreviewUrl = computed(() =>
	globalBackgroundPath.value ? convertFileSrc(globalBackgroundPath.value) : null,
)

async function pickGlobalBackground() {
	const selected = await open({
		multiple: false,
		filters: [
			{
				name: formatMessage(notices.backgroundFilter),
				extensions: [
					'png',
					'jpg',
					'jpeg',
					'webp',
					'gif',
					'mp4',
					'webm',
					'mov',
					'mkv',
					'html',
					'htm',
				],
			},
		],
	})
	if (!selected) return

	pickingBackground.value = true
	backgroundSizeWarning.value = ''
	try {
		const fileInfo = await stat(selected)
		if (fileInfo.size / (1024 * 1024) > BACKGROUND_SIZE_WARNING_THRESHOLD_MB) {
			backgroundSizeWarning.value = formatMessage(notices.backgroundLarge, {
				size: (fileInfo.size / (1024 * 1024)).toFixed(0),
			})
		}

		const previousPath = globalBackgroundPath.value
		const cachedPath = await modlexCacheGlobalBackground(selected)
		await persistGlobalBackground({ path: cachedPath })
		if (previousPath && previousPath !== cachedPath) {
			await modlexRemoveCachedGlobalBackground(previousPath).catch(() => {})
		}
	} catch (error) {
		showInlineNotice(
			error instanceof Error ? error.message : formatMessage(notices.backgroundFailed),
		)
	} finally {
		pickingBackground.value = false
	}
}

async function removeGlobalBackground() {
	const previousPath = globalBackgroundPath.value
	await persistGlobalBackground({ path: null })
	backgroundSizeWarning.value = ''
	if (previousPath) {
		await modlexRemoveCachedGlobalBackground(previousPath).catch(() => {})
	}
}

function onOpacityChange(percent: number) {
	persistGlobalBackground({ opacity: percent / 100 })
}

function onBackgroundVolume(percent: number) {
	persistBackgroundVolume(percent / 100)
}

function onBlurChange(value: number) {
	persistGlobalBackground({ blurPx: value })
}

const modlexNavGlassOpacityPct = computed({
	get: () => Math.round(modlexNavGlassOpacity.value * 100),
	set: (percent: number) => {
		modlexNavGlassOpacity.value = percent / 100
	},
})

// Отрезок видео и кадр паузы. Длительность берём из метаданных превью.
const bgPreviewVideo = ref<HTMLVideoElement | null>(null)
const bgDurationSec = ref(0)
// GIF: длительность считаем по кадрам (WebCodecs); если декодера нет — отрезок для GIF недоступен
const gifPreviewFailed = ref(false)
const gifPreviewAt = ref(-1)
const gifTimelineSupported = computed(() => gifDecodingSupported && !gifPreviewFailed.value)
watch(
	globalBackgroundPath,
	() => {
		bgDurationSec.value = 0
		gifPreviewFailed.value = false
		gifPreviewAt.value = -1
		if (globalBackgroundIsGif.value && gifDecodingSupported && globalBackgroundPreviewUrl.value) {
			readGifInfo(globalBackgroundPreviewUrl.value)
				.then((info) => {
					bgDurationSec.value = Math.floor(info.totalMs / 100) / 10
				})
				.catch(() => {
					gifPreviewFailed.value = true
				})
		}
	},
	{ immediate: true },
)
function onPreviewMeta(event: Event) {
	const duration = (event.target as HTMLVideoElement).duration
	bgDurationSec.value = Number.isFinite(duration) ? Math.floor(duration * 10) / 10 : 0
}
const trimStartSec = computed(() => globalBackgroundTrimStart.value)
const trimEndSec = computed(() =>
	globalBackgroundTrimEnd.value > 0 ? globalBackgroundTrimEnd.value : bgDurationSec.value,
)
const freezeSec = computed(() =>
	globalBackgroundFreezeAt.value >= 0
		? globalBackgroundFreezeAt.value
		: globalBackgroundTrimStart.value,
)
function scrubPreview(seconds: number) {
	if (globalBackgroundIsGif.value) {
		gifPreviewAt.value = seconds
		return
	}
	const video = bgPreviewVideo.value
	if (!video) return
	try {
		video.currentTime = seconds
	} catch {
		// метаданные ещё не готовы
	}
}
function onTrimStart(value: number) {
	const start = Math.min(value, Math.max(0, trimEndSec.value - 0.1))
	persistBackgroundRange({ start })
	scrubPreview(start)
}
function onTrimEnd(value: number) {
	const end = Math.max(value, trimStartSec.value + 0.1)
	// «до конца файла» храним как 0
	persistBackgroundRange({ end: end >= bgDurationSec.value - 0.05 ? 0 : end })
	scrubPreview(end)
}
function onFreeze(value: number) {
	persistBackgroundRange({ freeze: value })
	scrubPreview(value)
}

function onAnimatedToggle(value: boolean | undefined) {
	persistGlobalBackground({ animated: !!value })
}

// ModLEX: превью фона в настройках — статичный кадр (без autoplay): живое видео рядом с
// таким же на главной удваивало декодирование и заметно лагало при открытых настройках.
// ===== END MODLEX =====

const newsSourceOptions: NewsSource[] = ['github', 'modrinth', 'off']

const instanceCustomizationModes: InstanceCustomizationMode[] = ['all', 'static', 'off']
function getCustomizationModeLabel(value: InstanceCustomizationMode): string {
	return (
		{
			all: formatMessage(notices.all),
			static: formatMessage(notices.static),
			off: formatMessage(notices.off),
		}[value] ?? value
	)
}

function getNewsLabel(value: NewsSource): string {
	return { github: 'GitHub', modrinth: 'Modrinth', off: formatMessage(notices.off) }[value] ?? value
}

const { locked: cfLocked, message: cfLockedMessage } = useFeatureFlag('curseforge_platform_v2')
const { locked: switchToStableLocked, message: switchToStableLockedMessage } = useFeatureFlag(
	'switch_to_stable_channel',
)
const { locked: switchToBetaLocked, message: switchToBetaLockedMessage } =
	useFeatureFlag('switch_to_beta_channel')
// const { enabled: musicFeatureEnabled } = useFeatureFlag('modlex_music')
const { enabled: multiLaunchFeatureEnabled } = useFeatureFlag('multi_account_launch')

const cfDisplayValue = computed(() => (cfLocked.value ? false : modlexEnableCurseForge.value))

// ===== MODLEX: акцентный цвет =====
const DEFAULT_ACCENT = '#8e32f3'
const accentColorForPicker = computed(() => modlexAccentColor.value || DEFAULT_ACCENT)
// ===== END MODLEX =====

// ===== MODLEX: расширенная кастомизация цвета =====
const showAdvancedTheme = ref(false)
const DEFAULT_BG = '#16181c'
const DEFAULT_PANEL = '#27292e'
const DEFAULT_TEXT = '#ffffff'
const DEFAULT_ICON = '#b0bac5'
const DEFAULT_CONSOLE_FILL = '#808080'
const DEFAULT_CONSOLE_RAIN = '#33ff33'
const DEFAULT_CONSOLE_BG = '#16181c'
const DEFAULT_DIVIDER = '#34363c'
// ===== END MODLEX =====

// ===== MODLEX: превью консоли запуска — временно отключено, см. шаблон выше =====
// const previewTerminal = ref<InstanceType<typeof BaseTerminal>>()
// ===== END MODLEX =====

const inlineNotice = ref<string | null>(null)
let inlineNoticeTimeout: ReturnType<typeof setTimeout> | null = null

function showInlineNotice(text: string) {
	if (inlineNoticeTimeout) clearTimeout(inlineNoticeTimeout)
	inlineNotice.value = text
	inlineNoticeTimeout = setTimeout(() => {
		inlineNotice.value = null
	}, 6000)
}

// ===== MODLEX: экспорт/импорт кода темы =====
const importThemeCodeInput = ref('')

async function copyThemeCode() {
	const code = exportThemeCode()
	try {
		await navigator.clipboard.writeText(code)
		showInlineNotice(formatMessage(notices.themeCopied))
	} catch {
		console.log('[ModLEX] код темы:', code)
		showInlineNotice(formatMessage(notices.copyFailed))
	}
}

function applyThemeCodeInput() {
	if (!importThemeCodeInput.value.trim()) return
	const ok = importThemeCode(importThemeCodeInput.value)
	showInlineNotice(formatMessage(ok ? notices.themeApplied : notices.themeInvalid))
	if (ok) importThemeCodeInput.value = ''
}
const importLayoutCodeInput = ref('')

async function copyLayoutCode() {
	const code = exportLayoutCode()
	try {
		await navigator.clipboard.writeText(code)
		showInlineNotice(formatMessage(notices.layoutCopied))
	} catch {
		console.log('[ModLEX] код раскладки:', code)
		showInlineNotice(formatMessage(notices.copyFailed))
	}
}

function applyLayoutCodeInput() {
	if (!importLayoutCodeInput.value.trim()) return
	const ok = importLayoutCode(importLayoutCodeInput.value)
	showInlineNotice(formatMessage(ok ? notices.layoutApplied : notices.layoutInvalid))
	if (ok) importLayoutCodeInput.value = ''
}
// ===== END MODLEX =====

// ===== MODLEX: канал обновлений =====
const updateChannel = ref<'stable' | 'beta'>('stable')
const switchingChannel = ref(false)
const betaModal = ref<InstanceType<typeof BetaChannelModal>>()

onMounted(async () => {
	updateChannel.value = (await getSettings()).modlex_update_channel ?? 'stable'
})

async function onBetaApproved() {
	switchingChannel.value = true
	try {
		const settings = await getSettings()
		settings.modlex_update_channel = 'beta'
		settings.modlex_beta_verified = true
		await setSettings(settings)
		updateChannel.value = 'beta'
		// Небольшая задержка — чтобы пользователь успел увидеть подтверждение
		// в модалке перед тем, как она закроется.
		setTimeout(() => betaModal.value?.hide(), 1200)
		// Немедленно перепроверяет обновления на новом канале и, если что-то
		// найдётся, сама скачивает и ставит — без ручного подтверждения
		// "Перезапустить и обновить", в отличие от обычного публичного канала.
		await requestImmediateUpdateCheck()
	} finally {
		switchingChannel.value = false
	}
}

async function returnToStableChannel() {
	switchingChannel.value = true
	try {
		const settings = await getSettings()
		settings.modlex_update_channel = 'stable'
		await setSettings(settings)
		updateChannel.value = 'stable'
	} finally {
		switchingChannel.value = false
	}
}

function onSwitchToBetaClick() {
	if (switchToBetaLocked.value) {
		showInlineNotice(switchToBetaLockedMessage.value)
		return
	}
	betaModal?.value?.show()
}

function onSwitchToStableClick() {
	if (switchToStableLocked.value) {
		showInlineNotice(switchToStableLockedMessage.value)
		return
	}
	returnToStableChannel()
}
// ===== END MODLEX =====

// ===== MODLEX: текст Discord Rich Presence =====
const discordMessage = ref('')
const discordIdleMessage = ref('')
let discordMessageSaveTimeout: ReturnType<typeof setTimeout> | null = null
let discordIdleMessageSaveTimeout: ReturnType<typeof setTimeout> | null = null

onMounted(async () => {
	const settings = await getSettings()
	discordMessage.value = settings.modlex_discord_message ?? ''
	discordIdleMessage.value = settings.modlex_discord_idle_message ?? ''
})

function onDiscordMessageInput(value: string) {
	discordMessage.value = value
	if (discordMessageSaveTimeout) clearTimeout(discordMessageSaveTimeout)
	discordMessageSaveTimeout = setTimeout(async () => {
		const settings = await getSettings()
		settings.modlex_discord_message = value.trim() || null
		await setSettings(settings)
	}, 500)
}

function onDiscordIdleMessageInput(value: string) {
	discordIdleMessage.value = value
	if (discordIdleMessageSaveTimeout) clearTimeout(discordIdleMessageSaveTimeout)
	discordIdleMessageSaveTimeout = setTimeout(async () => {
		const settings = await getSettings()
		settings.modlex_discord_idle_message = value.trim() || null
		await setSettings(settings)
	}, 500)
}

// ===== END MODLEX =====

onBeforeUnmount(() => {
	if (inlineNoticeTimeout) clearTimeout(inlineNoticeTimeout)
	if (discordMessageSaveTimeout) clearTimeout(discordMessageSaveTimeout)
	if (discordIdleMessageSaveTimeout) clearTimeout(discordIdleMessageSaveTimeout)
})

function onToggleModrinth(value: boolean) {
	if (!value && modlexEnableModrinth.value && !cfDisplayValue.value) {
		showInlineNotice(formatMessage(notices.curseforgeUnavailable))
		return
	}
	modlexEnableModrinth.value = value
}

function onToggleCurseForge(value: boolean) {
	if (cfLocked.value) {
		showInlineNotice(cfLockedMessage.value)
		return
	}
	if (!value && modlexEnableCurseForge.value && !modlexEnableModrinth.value) {
		showInlineNotice(formatMessage(notices.platformRequired))
		return
	}
	modlexEnableCurseForge.value = value
}
</script>

<style scoped>
.settings-section {
	padding-bottom: 1.25rem;
	margin-bottom: 1.25rem;
	border-bottom: 1px solid var(--color-divider);
}

.settings-section:last-child {
	border-bottom: none;
	margin-bottom: 0;
	padding-bottom: 0;
}

.modlex-locked {
	opacity: 0.4;
	pointer-events: none;
}

[data-settings-anchor] {
	scroll-margin-top: 4.5rem;
}

.settings-section__title {
	font-size: 1.1rem;
	font-weight: 600;
	margin-bottom: 0.75rem;
	color: var(--color-contrast);
}

.settings-section__desc {
	margin: 0 0 1rem;
	font-size: 0.875rem;
	color: var(--color-secondary);
}

.setting-row {
	display: flex;
	align-items: center;
	gap: 1rem;
	padding: 0.5rem 0;
}

.setting-row__info {
	flex: 1;
	min-width: 0;
}

.setting-row__label {
	margin: 0 0 0.2rem;
	font-size: 1rem;
	font-weight: 700;
	color: var(--color-contrast);
}

.setting-row__desc {
	margin: 0;
	font-size: 0.875rem;
	color: var(--color-secondary);
}

.platform-row {
	gap: 0.75rem;
}

.platform-logo {
	width: 2rem;
	height: 2rem;
	flex-shrink: 0;
	border-radius: 0.375rem;
	display: flex;
	align-items: center;
	justify-content: center;
	overflow: hidden;
}

.platform-logo img,
.platform-logo svg {
	width: 100%;
	height: 100%;
	object-fit: contain;
}

.modrinth-logo {
	background: #1bd96a1a;
}

.cf-logo {
	background: #f164361a;
}

.settings-dropdown {
	flex-shrink: 0;
	min-width: 140px;
}

.platform-warning {
	margin: 0.5rem 0 0;
	font-size: 0.8rem;
	color: var(--color-orange);
}

.bg-preview {
	width: 100%;
	max-width: 24rem;
	aspect-ratio: 16 / 9;
	border-radius: 0.75rem;
	overflow: hidden;
	border: 1px solid var(--color-button-bg);
	margin-bottom: 0.75rem;
}

.bg-preview__media {
	width: 100%;
	height: 100%;
	object-fit: cover;
}

.modlex-slider {
	width: 20rem;
	max-width: 100%;
}

.toggle-lock-wrapper--locked {
	opacity: 0.5;
	filter: grayscale(1);
}

.toggle-lock-wrapper--locked :deep(button) {
	cursor: not-allowed;
}

.settings-notice {
	width: fit-content;
	max-width: 26rem;
	margin-bottom: 0.5rem;
	padding: 0.6rem 1.1rem;
	border-radius: 999px;
	border: 1px solid rgba(255, 255, 255, 0.25);
	background: rgba(59, 130, 246, 0.28);
	/* ModLEX: сборка минифицирует соседние backdrop-filter/-webkit-backdrop-filter
	   с одинаковым значением так, что стандартное свойство пропадает — не пишем
	   -webkit-, WebView2 в нём не нуждается. */
	backdrop-filter: blur(16px);
	box-shadow: 0 4px 20px rgba(0, 0, 0, 0.25);
	color: #fff;
	font-size: 0.875rem;
	font-weight: 600;
	text-align: center;
}

.settings-notice-fade-enter-active,
.settings-notice-fade-leave-active {
	transition:
		opacity 0.2s ease,
		transform 0.2s ease;
}

.settings-notice-fade-enter-from,
.settings-notice-fade-leave-to {
	opacity: 0;
	transform: translateY(-0.5rem);
}

.advanced-theme {
	margin-top: 0.75rem;
	padding-top: 0.75rem;
	border-top: 1px solid var(--color-divider);
}

.color-picker {
	width: 2.25rem;
	height: 2.25rem;
	padding: 0;
	border: 1px solid var(--color-divider);
	border-radius: 0.5rem;
	background: none;
	cursor: pointer;
}

.color-picker::-webkit-color-swatch-wrapper {
	padding: 2px;
}

.color-picker::-webkit-color-swatch {
	border: none;
	border-radius: 0.375rem;
}

.console-settings-controls {
	display: flex;
	flex-direction: column;
	gap: 1rem;
	margin-top: 1rem;
}

.console-field {
	display: flex;
	flex-direction: column;
	gap: 0.375rem;
}

.console-field__label {
	font-size: 0.875rem;
	font-weight: 600;
	color: var(--color-contrast);
}

.console-text-input {
	padding: 0.5rem 0.75rem;
	border: 1px solid var(--color-divider);
	border-radius: 0.5rem;
	background: var(--color-button-bg);
	color: var(--color-contrast);
	font-size: 0.875rem;
}

.console-text-input--narrow {
	width: 3rem;
	text-align: center;
}

.console-preview {
	width: 100%;
	height: 260px;
	border-radius: 0.75rem;
	overflow: hidden;
}
</style>
