import { expect, test } from '@playwright/test'

test('dashboard renders current session, filters, and recent entries', async ({ page }) => {
  await page.goto('/')

  await expect(page.getByRole('heading', { name: 'TimesDev' })).toBeVisible()
  await expect(page.getByRole('heading', { name: 'Historique' })).toBeVisible()
  await expect(page.getByText('Sessions recentes')).toBeVisible()

  await page.getByRole('button', { name: '7j' }).click()
  await expect(page.getByRole('button', { name: '7j' })).toHaveAttribute('aria-pressed', 'true')
})
