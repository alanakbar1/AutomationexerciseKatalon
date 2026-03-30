import static com.kms.katalon.core.checkpoint.CheckpointFactory.findCheckpoint
import static com.kms.katalon.core.testcase.TestCaseFactory.findTestCase
import static com.kms.katalon.core.testdata.TestDataFactory.findTestData
import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import static com.kms.katalon.core.testobject.ObjectRepository.findWindowsObject
import com.kms.katalon.core.checkpoint.Checkpoint as Checkpoint
import com.kms.katalon.core.cucumber.keyword.CucumberBuiltinKeywords as CucumberKW
import com.kms.katalon.core.mobile.keyword.MobileBuiltInKeywords as Mobile
import com.kms.katalon.core.model.FailureHandling as FailureHandling
import com.kms.katalon.core.testcase.TestCase as TestCase
import com.kms.katalon.core.testdata.TestData as TestData
import com.kms.katalon.core.testng.keyword.TestNGBuiltinKeywords as TestNGKW
import com.kms.katalon.core.testobject.TestObject as TestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webui.keyword.WebUiBuiltInKeywords as WebUI
import com.kms.katalon.core.windows.keyword.WindowsBuiltinKeywords as Windows
import internal.GlobalVariable as GlobalVariable
import org.openqa.selenium.Keys as Keys

WebUI.openBrowser('')

WebUI.navigateToUrl('https://automationexercise.com/login')

WebUI.delay(2)

WebUI.refresh()

WebUI.setText(findTestObject('Object Repository/UserLogin/input_Login to your account_email'),'alanakbar1@gmail.com')

WebUI.setText(findTestObject('Object Repository/UserLogin/input_Login to your account_password'), 'Alan123')

WebUI.click(findTestObject('Object Repository/UserLogin/button_Login'))

WebUI.navigateToUrl('https://automationexercise.com/')

WebUI.delay(1)

WebUI.mouseOver(findTestObject('DeleteAddtoCart/Page_Automation Exercise/div_Rs. 500'))

WebUI.click(findTestObject('DeleteAddtoCart/Page_Automation Exercise/a_Add to cart'))

WebUI.click(findTestObject('DeleteAddtoCart/Page_Automation Exercise/button_Continue Shopping'))

WebUI.click(findTestObject('DeleteAddtoCart/Page_Automation Exercise/a_Cart'))

WebUI.click(findTestObject('DeleteAddtoCart/Page_Automation Exercise - Checkout/html_Automation Exercise - Checkout'))

WebUI.click(findTestObject('DeleteAddtoCart/Page_Automation Exercise - Checkout/i_fa fa-times'))

