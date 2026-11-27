import { createApp } from 'vue'
import App from './App.vue'
import { createAppI18n } from './i18n'
import './design/tokens.css'
import './design/bundle.css'
import './style.css'

createApp(App).use(createAppI18n()).mount('#app')
