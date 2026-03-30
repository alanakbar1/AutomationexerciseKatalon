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

WebUI.setText(findTestObject('Usersignup/input_Name'), 'Alan')

WebUI.setText(findTestObject('Usersignup/input_Email Address'), 'alanakbar1@gmail.com')

WebUI.click(findTestObject('Usersignup/button_Signup'))

WebUI.click(findTestObject('UserRegistrasi/input_Mr_id_gender1'))

WebUI.click(findTestObject('Object Repository/UserRegistrasi/input__password'))

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input__password'),'Alan123' )

WebUI.selectOptionByLabel(findTestObject('UserRegistrasi/dropdown_day'), '22', false)

WebUI.selectOptionByLabel(findTestObject('UserRegistrasi/dropdown_month'), 'August', false)

WebUI.selectOptionByLabel(findTestObject('Object Repository/UserRegistrasi/dropdown_year'), '1999', false)

WebUI.click( findTestObject('Object Repository/UserRegistrasi/Sign up for our newsletter'))

WebUI.click(findTestObject('Object Repository/UserRegistrasi/Receive special offers from our partners'))

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input__first_name'), 'Alan')

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input__last_name'), 'Akbar')

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input_Company_company'), 'PT Sejatra')

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input_(Street address, P.O. Box, Company na_957d3e'), 'Jl.Perjuangan')

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input_Address 2_address2'), 'JL.Kebon Jeruk')

WebUI.selectOptionByLabel(findTestObject('Object Repository/UserRegistrasi/dropdown_country'), 'Singapore', false)

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input__state'), 'Singapore')

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input__city'), 'Singapore south')

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input__zipcode'), '123')

WebUI.setText(findTestObject('Object Repository/UserRegistrasi/input__mobile_number'), '082125875011')

WebUI.click(findTestObject('Object Repository/UserRegistrasi/button_Create Account'))

